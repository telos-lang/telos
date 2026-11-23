//! Archon end to end over a real Universe: discovery, targets, toolchain,
//! path dependencies, plan construction, and execution through the compiler.
//!
//! No package here has a `Archon.toml`; the compiler is only ever given the
//! plan Archon builds.

use archon::build::ProjectGraph;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::sync::{Mutex, OnceLock};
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

fn archon_docsite_build(args: &[&str]) -> u8 {
    static DOCSITE_BUILD_LOCK: Mutex<()> = Mutex::new(());
    let _guard = DOCSITE_BUILD_LOCK.lock().expect("docsite build lock");
    // Docsite tests share the Vite app and its dist/client output.
    archon(args)
}

fn path(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn write_generation_fixture(root: &Path, archon_binary: &Path) {
    let bin = root.join("bin");
    let universe = root.join("lib/telos/universe.telosc");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(universe.parent().unwrap()).unwrap();
    let archon_component = executable_component("archon");
    let telos_component = executable_component("telos");
    std::fs::copy(archon_binary, bin.join(&archon_component)).unwrap();
    std::fs::write(bin.join(&telos_component), b"telos fixture bytes").unwrap();
    std::fs::copy(universe_path(), &universe).unwrap();
    let manifest = telos_toolchain_info::build_manifest(
        root,
        telos_toolchain_info::GenerationVersions {
            toolchain: "0.1.0-test.1".into(),
            archon: env!("CARGO_PKG_VERSION").into(),
            telos: "0.1.0".into(),
        },
        "aarch64-apple-darwin".into(),
        "a".repeat(40),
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
    let basic = ProcessCommand::new(env!("CARGO_BIN_EXE_archon"))
        .args(["--version"])
        .current_dir(scratch.path())
        .env_remove("ARCHON_TOOLCHAIN")
        .output()
        .unwrap();
    assert!(basic.status.success());
    let lines = String::from_utf8(basic.stdout).unwrap().lines().map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(lines[0], format!("archon {}", env!("CARGO_PKG_VERSION")));
    let built_at = lines[1].strip_prefix("Built at: ").expect("labeled build timestamp");
    assert!(built_at.contains('T') && built_at.ends_with('Z'), "{built_at}");
    if let Ok(epoch) = std::env::var("SOURCE_DATE_EPOCH") {
        let expected = telos_toolchain_info::format_epoch_utc(epoch.parse().unwrap()).unwrap();
        assert_eq!(built_at, expected);
    }
    assert!(lines[2] == "Universe: live" || lines[2] == "Universe: embedded");

    let verbose = ProcessCommand::new(env!("CARGO_BIN_EXE_archon"))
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
fn version_verbose_reads_and_verifies_a_published_generation() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("0.1.0-test.1/aarch64-apple-darwin");
    write_generation_fixture(&root, Path::new(env!("CARGO_BIN_EXE_archon")));
    let executable = root.join("bin").join(executable_component("archon"));
    let output = ProcessCommand::new(&executable).args(["--version", "--verbose"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Toolchain version: 0.1.0-test.1"));
    assert!(stdout.contains("Generation digest: blake3:"));
    assert!(stdout.contains("Compatibility digest: blake3:"));
    assert!(stdout.contains("Universe artifact digest: blake3:"));
    assert!(stdout.contains("Installed path:"));

    let manifest_path = root.join("manifest.json");
    let mut manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    manifest["digests"]["universe_artifact"] = serde_json::Value::String(format!("blake3:{}", "0".repeat(64)));
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let output = ProcessCommand::new(&executable).args(["--version", "--verbose"]).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Universe artifact"));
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
        &format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            path(universe_path())
        ),
    );
    directory
}

fn toolchain_with_docsite(root: &Path) -> PathBuf {
    let directory = root.join("toolchain-docsite");
    let app = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("workspace root").join("apps/telos-docs");
    write(
        &directory,
        "toolchain.toml",
        &format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\ndocsite = \"{}\"\n",
            path(universe_path()),
            path(&app)
        ),
    );
    directory
}

const UTIL_KEY: &str = "class Key {\n  mut _n: Int\n\n  init Self(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int = _n\n}\n\nexport Key\n";

fn standalone_app(root: &Path) -> PathBuf {
    write(
        root,
        "solo/Archon.toml",
        "[package]\nname = \"solo\"\nnamespace = \"solo\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"solo\"\nentry = \"solo.main\"\n",
    );
    write(root, "solo/src/.telos", "expose .main\n");
    write(root, "solo/src/main.telos", "System.print(\"solo ran\")\n");
    root.join("solo/Archon.toml")
}

#[test]
fn ordinary_package_named_universe_loads_in_archon() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = scratch.path().join("universe/Archon.toml");
    write(
        scratch.path(),
        "universe/Archon.toml",
        "[package]\nname = \"universe\"\nnamespace = \"example_universe\"\nversion = \"0.2.0\"\n\n[lib]\n",
    );

    let graph = ProjectGraph::load(&manifest).expect("ordinary package name is accepted");
    let root = &graph.nodes[graph.root()];
    assert_eq!(root.manifest.package.name.as_str(), "universe");
    assert_eq!(root.manifest.package.namespace.as_str(), "example_universe");
}

#[test]
fn clean_removes_only_selected_package_state_without_a_toolchain() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    write(scratch.path(), "solo/.telos/build/debug/solo.telosc", "generated");
    write(scratch.path(), "solo/published/solo.telosc", "published");
    write(scratch.path(), "other/.telos/objects/keep", "other package");
    assert_eq!(archon(&["clean", "--manifest-path", path(&manifest)]), 0);
    assert!(!scratch.path().join("solo/.telos").exists());
    assert!(scratch.path().join("solo/src/main.telos").is_file());
    assert_eq!(std::fs::read_to_string(scratch.path().join("solo/published/solo.telosc")).unwrap(), "published");
    assert!(scratch.path().join("other/.telos/objects/keep").is_file());
    assert_eq!(archon(&["clean", "--manifest-path", path(&manifest)]), 0, "cleanup is idempotent");
}

#[test]
fn doc_clean_removes_only_documentation_without_a_toolchain() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    write(scratch.path(), "solo/.telos/doc/site/index.html", "documentation");
    write(scratch.path(), "solo/.telos/build/debug/solo.telosc", "generated");
    assert_eq!(archon(&["doc", "clean", "--manifest-path", path(&manifest)]), 0);
    assert!(!scratch.path().join("solo/.telos/doc").exists());
    assert!(
        scratch.path().join("solo/.telos/build/debug/solo.telosc").is_file(),
        "documentation cleanup must preserve build state"
    );
}

#[test]
fn doc_build_requires_a_renderer_from_the_selected_toolchain_before_writing_output() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain(scratch.path());
    assert_eq!(
        archon(&["doc", "build", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]),
        1
    );
    assert!(
        !scratch.path().join("solo/.telos/doc").exists(),
        "a missing renderer must leave no partial documentation output"
    );
}

#[test]
fn doc_build_generates_the_modern_site_in_package_local_state() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain_with_docsite(scratch.path());
    assert_eq!(
        archon_docsite_build(&["doc", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]),
        0
    );
    let site = scratch.path().join("solo/.telos/doc/site");
    assert!(site.join("index.html").is_file());
    assert!(site.join("api-docs.json").is_file());
    assert!(scratch.path().join("solo/.telos/doc/bundles/solo-0.1.0.json").is_file());
}

#[test]
fn doc_no_universe_omits_the_toolchain_universe() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain_with_docsite(scratch.path());
    assert_eq!(
        archon_docsite_build(&["doc", "--no-universe", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]),
        0
    );
    let bundles = scratch.path().join("solo/.telos/doc/bundles");
    assert!(bundles.join("solo-0.1.0.json").is_file());
    assert!(
        !bundles.join("universe-0.1.0.json").exists(),
        "--no-universe leaves Universe out of the collection"
    );
}

#[test]
fn doc_dependencies_emits_a_bundle_for_every_resolved_package() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = app_with_path_dependency(scratch.path());
    let toolchain = toolchain_with_docsite(scratch.path());
    assert_eq!(
        archon_docsite_build(&["doc", "--dependencies", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]),
        0
    );
    let bundles = scratch.path().join("app/.telos/doc/bundles");
    assert!(bundles.join("app-0.1.0.json").is_file());
    assert!(bundles.join("util-0.2.0.json").is_file());
    let collection: serde_json::Value = serde_json::from_slice(&std::fs::read(scratch.path().join("app/.telos/doc/site/api-docs.json")).unwrap()).unwrap();
    assert_eq!(collection["schema"], 2, "Archon emits the collection schema accepted by telos-docs");
    let site = scratch.path().join("app/.telos/doc/site/packages");
    assert!(site.join("app/0.1.0/index.html").is_file(), "the root site links the application package route");
    assert!(
        site.join("util/0.2.0/index.html").is_file(),
        "the root site links every dependency package route"
    );
}

fn app_with_path_dependency(root: &Path) -> PathBuf {
    write(
        root,
        "util/Archon.toml",
        "[package]\nname = \"util\"\nnamespace = \"util\"\nversion = \"0.2.0\"\n\n[lib]\nroot = \"util\"\n",
    );
    write(root, "util/src/.telos", "expose .key\n");
    write(root, "util/src/key.telos", UTIL_KEY);
    write(
        root,
        "app/Archon.toml",
        "[package]\nname = \"app\"\nnamespace = \"app\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"app\"\nentry = \"app.main\"\n\n[dependencies]\nutil = { path = \"../util\" }\n",
    );
    write(root, "app/src/.telos", "expose .main\n");
    write(
        root,
        "app/src/main.telos",
        "from util.key import Key\n\nSystem.print(\"app \\(Key.call(3).value)\")\n",
    );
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
    let artifact = scratch.path().join("solo/.telos/build/debug/solo-0.1.0.telosc");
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
    assert!(
        scratch.path().join("util/.telos/build/debug/util-0.2.0.telosc").is_file(),
        "the dependency was frozen below its own package"
    );
    assert!(scratch.path().join("app/.telos/build/debug/app-0.1.0.telosc").is_file());

    // Source is irrelevant to the second build of an unchanged graph's plan:
    // the dependency artifact is what the compiler imports.
    let mut check = vec!["check"];
    check.extend(common);
    assert_eq!(archon(&check), 0);
}

#[test]
fn transitive_path_dependencies_build_in_dependency_order() {
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path();
    let manifest = app_with_path_dependency(root);
    write(
        root,
        "leaf/Archon.toml",
        "[package]\nname = \"leaf\"\nnamespace = \"leaf\"\nversion = \"0.1.0\"\n\n[lib]\n",
    );
    write(root, "leaf/src/.telos", "expose .key\n");
    write(root, "leaf/src/key.telos", UTIL_KEY);
    write(
        root,
        "util/Archon.toml",
        "[package]\nname = \"util\"\nnamespace = \"util\"\nversion = \"0.2.0\"\n\n[lib]\nroot = \"util\"\n\n[dependencies]\nleaf = { path = \"../leaf\" }\n",
    );
    let graph = ProjectGraph::load(&manifest).expect("resolve graph");
    assert!(graph.find_by_package_name("util").unwrap() < graph.find_by_package_name("leaf").unwrap());
    let toolchain = toolchain(root);
    assert_eq!(archon(&["check", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]), 0);
    assert!(root.join("leaf/.telos/build/debug/leaf-0.1.0.telosc").is_file());
    assert!(root.join("util/.telos/build/debug/util-0.2.0.telosc").is_file());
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
    assert_eq!(
        archon(&["run", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain), "--bin", "ghost"]),
        1
    );

    // A registry dependency is reported, not reinterpreted as a path.
    write(
        scratch.path(),
        "reg/Archon.toml",
        "[package]\nname = \"reg\"\nnamespace = \"reg\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"reg\"\nentry = \"reg.main\"\n\n[dependencies]\nparse = \"^1.0\"\n",
    );
    let registry = scratch.path().join("reg/Archon.toml");
    assert_eq!(archon(&["check", "--manifest-path", path(&registry), "--toolchain", path(&toolchain)]), 1);

    // A missing explicit manifest never falls back to discovery.
    assert_eq!(
        archon(&[
            "check",
            "--manifest-path",
            path(&scratch.path().join("nope/Archon.toml")),
            "--toolchain",
            path(&toolchain)
        ]),
        1
    );
}

/// A package `calc` with a library, a `runtime` test target over `cases`, and
/// `testkit` as a development dependency. `cases` is the body of the test
/// entry after the harness and suite are constructed.
fn calc_with_tests(root: &Path, cases: &str) -> PathBuf {
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    write(
        root,
        "calc/Archon.toml",
        &format!(
            "[package]\nname = \"calc\"\nnamespace = \"calc\"\nversion = \"0.1.0\"\n\n[lib]\nroot = \"calc\"\n\n[tests]\nnamespace = \"calc_tests\"\n\n[[test]]\nname = \"runtime\"\nentry = \"calc_tests.main\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(root, "calc/src/.telos", "expose .math\n");
    write(
        root,
        "calc/src/math.telos",
        "class Math {\n  Self.double(_ n: Int) -> Int = n * 2\n}\n\nexport Math\n",
    );
    write(root, "calc/tests/.telos", "expose .main\n");
    write(
        root,
        "calc/tests/main.telos",
        &format!(
            "from testkit.suite import Suite\nfrom testkit.harness import Harness\nfrom calc.math import Math\n\nlet suite = Suite(\"math\")\n{cases}\nlet harness = Harness()\nharness.register(suite)\nharness.run\n"
        ),
    );
    root.join("calc/Archon.toml")
}

const PASSING_CASES: &str =
    "suite.case(\"doubles\") || {\n  if Math.double(2) != 4 {\n    throw Error(\"expected 4\")\n  }\n}\nsuite.skip(\"later\", reason: \"not yet\")\n";

fn archon_test(manifest: &Path, toolchain: &Path, extra: &[&str]) -> u8 {
    let mut args = vec!["test", "--manifest-path", path(manifest), "--toolchain", path(toolchain)];
    args.extend(extra);
    archon(&args)
}

#[test]
fn a_registered_test_target_runs_under_the_harness_and_leaves_the_production_artifact_alone() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = calc_with_tests(scratch.path(), PASSING_CASES);
    let toolchain = toolchain(scratch.path());
    assert_eq!(archon_test(&manifest, &toolchain, &[]), 0, "passing cases and a skip succeed");

    let target = scratch.path().join("calc/.telos/build/debug");
    let library = target.join("calc-0.1.0.telosc");
    let overlay = target.join("dev/calc-0.1.0/test-runtime.telosc");
    assert!(library.is_file(), "the package under test was frozen as an ordinary library artifact");
    assert!(overlay.is_file(), "the overlay is written below dev/, keyed by kind and name");
    assert_ne!(
        std::fs::read(&library).unwrap(),
        std::fs::read(&overlay).unwrap(),
        "the overlay is not the production artifact"
    );
}

#[test]
fn a_failing_case_a_crash_and_a_binary_that_reports_nothing_all_fail_the_run() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());

    let failing = calc_with_tests(
        &scratch.path().join("failing"),
        "suite.case(\"wrong\") || {\n  if Math.double(2) != 5 {\n    throw Error(\"expected 5\")\n  }\n}\n",
    );
    assert_eq!(archon_test(&failing, &toolchain, &[]), 1, "a raising case fails the run");

    let crashing = calc_with_tests(
        &scratch.path().join("crashing"),
        "suite.case(\"fine\") || { }\nthrow Error(\"escaped registration\")\n",
    );
    assert_eq!(archon_test(&crashing, &toolchain, &[]), 1, "an error outside any case fails the run");

    // Negative control for the two above: the same shape with a passing body succeeds.
    let passing = calc_with_tests(&scratch.path().join("passing"), "suite.case(\"fine\") || { }\n");
    assert_eq!(archon_test(&passing, &toolchain, &[]), 0);

    let silent = calc_with_tests(&scratch.path().join("silent"), "");
    std::fs::write(
        scratch.path().join("silent/calc/tests/main.telos"),
        "from calc.math import Math\n\nSystem.print(\"forgot to run the harness\")\n",
    )
    .unwrap();
    assert_eq!(archon_test(&silent, &toolchain, &[]), 1, "a target that reports no cases is not a pass");
}

#[test]
fn a_filter_outside_a_failing_case_does_not_decide_the_outcome() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(
        scratch.path(),
        "suite.case(\"good\") || { }\nsuite.case(\"bad\") || {\n  throw Error(\"nope\")\n}\n",
    );
    assert_eq!(archon_test(&manifest, &toolchain, &[]), 1);
    assert_eq!(archon_test(&manifest, &toolchain, &["::good"]), 0, "only selected cases decide the outcome");
    assert_eq!(archon_test(&manifest, &toolchain, &["::bad"]), 1);
}

#[test]
fn a_development_dependency_is_visible_to_tests_and_invisible_to_production_code() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), PASSING_CASES);
    assert_eq!(archon_test(&manifest, &toolchain, &["--test", "runtime"]), 0, "tests import testkit");
    assert_eq!(
        archon_test(&manifest, &toolchain, &["--test", "ghost"]),
        1,
        "an unknown test target is an error"
    );

    // The library tries to import the development-only dependency.
    write(
        scratch.path(),
        "calc/src/math.telos",
        "from testkit.suite import Suite\n\nclass Math {\n  Self.double(_ n: Int) -> Int = n * 2\n}\n\nexport Math\n",
    );
    let status = archon(&["check", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]);
    assert_eq!(status, 1, "production code cannot see a dev-dependency");
}

#[test]
fn a_hanging_case_times_out_and_the_remaining_cases_still_run() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(
        scratch.path(),
        "suite.case(\"first\") || { }\nsuite.case(\"hangs\") || {\n  let mut n = 0\n  while true { n = n + 1 }\n}\nsuite.case(\"after\") || { }\n",
    );
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_archon"))
        .args(["test", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain), "--timeout", "1"])
        .output()
        .expect("run archon");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "a timeout fails the run: {stdout}");
    assert!(
        stdout.contains("TIMEOUT calc_tests::math::hangs") || stdout.contains("::math::hangs: body after 1s"),
        "{stdout}"
    );
    assert!(stdout.contains("restarted `runtime` 1 time(s)"), "{stdout}");
    assert!(stdout.contains("2 passed, 1 failed"), "first and after both ran: {stdout}");
    // The timeout is per case and opt-out: with the hang excluded nothing times out.
    assert_eq!(archon_test(&manifest, &toolchain, &["::after", "--timeout", "1"]), 0);
}

fn archon_output(manifest: &Path, toolchain: &Path, extra: &[&str]) -> (Option<i32>, String) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_archon"))
        .args(["test", "--manifest-path", path(manifest), "--toolchain", path(toolchain)])
        .args(extra)
        .output()
        .expect("run archon");
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    (output.status.code(), text)
}

#[test]
fn a_wrong_shape_test_method_is_rejected_at_compile_time() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");
    let with = |methods: &str| {
        std::fs::write(
            &entry,
            format!("from testkit import Harness, TestCatalog, test\n\nclass Checks {{\n{methods}\n}}\n\nlet harness = Harness()\nharness.register(TestCatalog.discover(Checks).suite)\nharness.run\n"),
        )
        .unwrap();
    };

    // Negative control: well-formed tests compile and run.
    // An empty `{ }` body yields `None`, which a `Unit` result check rejects at run time
    // (separate quirk), so the control body ends in a statement.
    with("  @test\n  passes() -> Unit { let _ = 0 }\n");
    let (code, text) = archon_output(&manifest, &toolchain, &[]);
    assert_eq!(code, Some(0), "a nullary Unit method is a valid test: {text}");

    for (methods, expected) in [
        ("  @test\n  needsInput(_ value: Int) -> Unit { }\n", "must take no parameters"),
        ("  @test\n  wrongResult() -> Int { 1 }\n", "must return `Unit`"),
        ("  @test\n  Self.classSide() -> Unit { }\n", "is class-side"),
        ("  @test\n  @test\n  twice() -> Unit { }\n", "already registered as a test"),
    ] {
        with(methods);
        let (code, text) = archon_output(&manifest, &toolchain, &["--no-run"]);
        assert!(matches!(code, Some(status) if status != 0), "{methods:?} must not compile: {text}");
        assert!(text.contains(expected), "{methods:?} should report `{expected}`: {text}");
    }
}

#[test]
fn the_test_catalog_lists_tests_without_running_any_body() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");
    // Bodies fail loudly if they ever run: a catalog read must not execute them.
    std::fs::write(
        &entry,
        "from testkit import Harness, TestCatalog, test\n\nclass Checks {\n  @test\n  alpha() -> Unit { let _ = 1 }\n  @test\n  beta() -> Unit { let _ = 2 }\n}\n\nlet harness = Harness()\nharness.register(TestCatalog.discover(Checks).suite)\nSystem.print(\"PROGRAM-RAN\")\nharness.run\n",
    )
    .unwrap();
    let (code, text) = archon_output(&manifest, &toolchain, &["--catalog"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("::Checks::alpha"), "{text}");
    assert!(text.contains("::Checks::beta"), "{text}");
    assert!(!text.contains("PROGRAM-RAN"), "catalog listing must not load or run the program: {text}");

    // Ids are stable across rebuilds and distinct per test.
    let ids = |text: &str| {
        text.lines()
            .filter(|line| line.contains("::Checks::"))
            .map(|line| line.to_owned())
            .collect::<Vec<_>>()
    };
    let first = ids(&text);
    // The fixture has both its authored `runtime` target and the inferred
    // `main` target. Each target carries the same package-owned registrations.
    assert_eq!(first.len(), 4, "{text}");
    let (_, again) = archon_output(&manifest, &toolchain, &["--catalog"]);
    assert_eq!(first, ids(&again), "ids are deterministic");
    let id = |line: &str| line.split("  ").nth(1).unwrap().to_owned();
    assert_ne!(id(&first[0]), id(&first[1]));

    // A name filter narrows the catalog.
    let (_, filtered) = archon_output(&manifest, &toolchain, &["--catalog", "alpha"]);
    assert!(filtered.contains("::Checks::alpha") && !filtered.contains("::Checks::beta"), "{filtered}");
}

#[test]
fn a_plan_from_the_catalog_keeps_deselected_tests_from_starting() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");
    std::fs::write(
        &entry,
        "from testkit import Harness, TestCatalog, test\n\nclass Checks {\n  @test\n  alpha() -> Unit { System.print(\"ALPHA-RAN\") }\n  @test\n  beta() -> Unit { System.print(\"BETA-RAN\") }\n}\n\nlet harness = Harness()\nharness.register(TestCatalog.discover(Checks).suite)\nharness.run\n",
    )
    .unwrap();
    let (_, listing) = archon_output(&manifest, &toolchain, &["--catalog"]);
    let beta = listing
        .lines()
        .find(|line| line.contains("::Checks::beta"))
        .and_then(|line| line.split("  ").nth(1))
        .expect("beta is in the catalog")
        .to_owned();

    // Selecting by compiler-issued id: no name filter reaches the runtime, so only
    // the plan keeps `alpha` from starting.
    let (code, text) = archon_output(&manifest, &toolchain, &["--id", &beta]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("plan: 1 of 2 catalog tests selected"), "{text}");
    assert!(text.contains("BETA-RAN"), "the selected test ran: {text}");
    assert!(!text.contains("ALPHA-RAN"), "a deselected test must not start: {text}");

    // A name filter plans the same way.
    let (code, text) = archon_output(&manifest, &toolchain, &["::alpha"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("ALPHA-RAN") && !text.contains("BETA-RAN"), "{text}");

    // An id that is not in this build's catalog is rejected before anything runs.
    let (code, text) = archon_output(&manifest, &toolchain, &["--id", &"0".repeat(32)]);
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("not in this artifact's catalog"), "{text}");
    assert!(!text.contains("ALPHA-RAN") && !text.contains("BETA-RAN"), "{text}");
}

#[test]
fn v2_module_tests_support_skip_isolation_modes_and_stable_ids() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");
    let source = |helper_body: &str| {
        format!(
            "from testkit import TestIsolation, isolate, skip, test\n\nfn helper() -> Int = {helper_body}\n\n@test\n@isolate(TestIsolation::InProcess)\nfn inProcPass() -> Unit {{\n  let _ = helper()\n  System.print(\"INPROC-RAN\")\n}}\n\n@test\n@isolate(TestIsolation::VirtualMachine)\nfn vmPass() -> Unit {{\n  System.print(\"VM-RAN\")\n}}\n\n@test\n@isolate(TestIsolation::Subprocess)\nfn subPass() -> Unit {{\n  System.print(\"SUB-RAN\")\n}}\n\n@test\n@skip(\"waiting on feature\")\nfn skippedCase() -> Unit {{\n  System.print(\"SKIP-RAN\")\n  throw Error(\"skipped test body must not run\")\n}}\n"
        )
    };
    std::fs::write(&entry, source("1")).unwrap();

    let (code, first_catalog) = archon_output(&manifest, &toolchain, &["--test", "runtime", "--catalog"]);
    assert_eq!(code, Some(0), "{first_catalog}");
    let extract_ids = |text: &str| {
        let mut lines: Vec<_> = text
            .lines()
            .filter(|line| line.contains("runtime::main::"))
            .map(str::to_owned)
            .collect();
        lines.sort();
        lines
    };
    let first_ids = extract_ids(&first_catalog);
    assert_eq!(first_ids.len(), 4, "{first_catalog}");

    // Unrelated edit triggers a rebuild, yet StableTestId values remain unchanged.
    std::fs::write(&entry, source("42")).unwrap();
    let (code, rebuilt_catalog) = archon_output(&manifest, &toolchain, &["--test", "runtime", "--catalog"]);
    assert_eq!(code, Some(0), "{rebuilt_catalog}");
    assert_eq!(first_ids, extract_ids(&rebuilt_catalog), "StableTestId must survive unrelated rebuild");

    // Running exercises InProcess, VirtualMachine, and Subprocess, while skipping @skip pre-VM.
    let (code, run_text) = archon_output(&manifest, &toolchain, &["--test", "runtime"]);
    assert_eq!(code, Some(0), "{run_text}");
    assert!(run_text.contains("INPROC-RAN"), "{run_text}");
    assert!(run_text.contains("VM-RAN"), "{run_text}");
    assert!(run_text.contains("SUB-RAN"), "{run_text}");
    assert!(!run_text.contains("SKIP-RAN"), "skipped test must not execute: {run_text}");
    assert!(run_text.contains("waiting on feature"), "{run_text}");
    assert!(run_text.contains("3 passed, 0 failed, 1 skipped"), "{run_text}");

    // Selecting by StableTestId works directly.
    let sub_id = first_ids
        .iter()
        .find(|line| line.contains("subPass"))
        .and_then(|line| line.split("  ").nth(1))
        .expect("subPass id")
        .to_owned();
    let (code, single_text) = archon_output(&manifest, &toolchain, &["--test", "runtime", "--id", &sub_id]);
    assert_eq!(code, Some(0), "{single_text}");
    assert!(single_text.contains("SUB-RAN"), "{single_text}");
    assert!(!single_text.contains("INPROC-RAN") && !single_text.contains("VM-RAN"), "{single_text}");
}

#[test]
fn v2_policy_diagnostics_reject_duplicate_orphan_and_invalid_skip_or_isolate() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");

    for (body, expected) in [
        (
            "from testkit import TestIsolation, isolate, test\n@test\n@isolate(TestIsolation::InProcess)\n@isolate(TestIsolation::Subprocess)\nfn dupIso() -> Unit { let _ = 1 }\n",
            "singleton policy",
        ),
        (
            "from testkit import skip, test\n@test\n@skip(\"one\")\n@skip(\"two\")\nfn dupSkip() -> Unit { let _ = 1 }\n",
            "singleton policy",
        ),
        (
            "from testkit import TestIsolation, isolate\n@isolate(TestIsolation::Subprocess)\nfn orphanIso() -> Unit { let _ = 1 }\n",
            "requires exactly one primary test registration",
        ),
        (
            "from testkit import skip\n@skip(\"orphan\")\nfn orphanSkip() -> Unit { let _ = 1 }\n",
            "requires exactly one primary test registration",
        ),
        (
            "from testkit import skip, test\n@test\n@skip(\"\")\nfn emptySkip() -> Unit { let _ = 1 }\n",
            "non-empty static String",
        ),
    ] {
        std::fs::write(&entry, body).unwrap();
        let (code, text) = archon_output(&manifest, &toolchain, &["--test", "runtime", "--no-run"]);
        assert!(matches!(code, Some(status) if status != 0), "{body}\n{text}");
        assert!(text.contains(expected), "expected `{expected}` for:\n{body}\ngot:\n{text}");
    }
}

#[test]
fn v2_class_owned_tests_construct_fresh_receivers_with_policies() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let manifest = calc_with_tests(scratch.path(), "");
    let entry = scratch.path().join("calc/tests/main.telos");
    std::fs::write(
        &entry,
        "from testkit import TestIsolation, isolate, skip, test\n\nclass StatefulChecks {\n  mut _count: Int\n\n  init Self() {\n    _count = 0\n  }\n\n  @test\n  @isolate(TestIsolation::InProcess)\n  first() -> Unit {\n    _count = _count + 1\n    if _count != 1 { throw Error(\"expected fresh receiver in first\") }\n    System.print(\"CLASS-FIRST-RAN\")\n  }\n\n  @test\n  @isolate(TestIsolation::InProcess)\n  second() -> Unit {\n    _count = _count + 1\n    if _count != 1 { throw Error(\"expected fresh receiver in second\") }\n    System.print(\"CLASS-SECOND-RAN\")\n  }\n\n  @test\n  @skip(\"class method skipped\")\n  skipped() -> Unit {\n    throw Error(\"skipped class test must not run\")\n  }\n}\n",
    )
    .unwrap();

    let (code, run_text) = archon_output(&manifest, &toolchain, &["--test", "runtime"]);
    assert_eq!(code, Some(0), "{run_text}");
    assert!(run_text.contains("CLASS-FIRST-RAN"), "{run_text}");
    assert!(run_text.contains("CLASS-SECOND-RAN"), "{run_text}");
    assert!(run_text.contains("class method skipped"), "{run_text}");
    assert!(run_text.contains("2 passed, 0 failed, 1 skipped"), "{run_text}");
}
