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
fn experimental_compiler_only_check_preserves_full_dependency_generations() {
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::section::SectionKind;

    let baseline = tempfile::tempdir().unwrap();
    let candidate = tempfile::tempdir().unwrap();
    let baseline_manifest = app_with_path_dependency(baseline.path());
    let candidate_manifest = app_with_path_dependency(candidate.path());
    let baseline_toolchain = toolchain(baseline.path());
    let candidate_toolchain = toolchain(candidate.path());
    let execute = |action: &str, manifest: &Path, toolchain: &Path, experimental: bool, label: &str| {
        let mut command = ProcessCommand::new(env!("CARGO_BIN_EXE_archon"));
        command.args([action, "--manifest-path", path(manifest), "--toolchain", path(toolchain)]);
        if experimental {
            command.env("TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS", "1");
        } else {
            command.env_remove("TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS");
        }
        #[cfg(feature = "perf-observability")]
        let report_path = manifest.parent().unwrap().join(format!("{label}.json"));
        #[cfg(feature = "perf-observability")]
        command.args(["--perf-report", path(&report_path)]);
        let started = std::time::Instant::now();
        let output = command.output().unwrap();
        println!("{label}: {:.3} ms", started.elapsed().as_secs_f64() * 1000.0);
        assert!(output.status.success(), "{label}: {}", String::from_utf8_lossy(&output.stderr));
        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{PerfPhase, PerfReport};
            let report = PerfReport::from_json_str(&std::fs::read_to_string(report_path).unwrap()).unwrap();
            let count = report.spans.iter().filter(|span| span.phase == PerfPhase::PackageVmCreate).count();
            println!("{label}: report {:.3} ms, VM creates {count}", report.elapsed_ns as f64 / 1e6);
            if label == "full-cold-check" {
                assert_eq!(count, 1);
            }
            if label == "compiler-cold-check" || label == "compiler-warm-check" {
                assert_eq!(count, 0, "{label}: {}", String::from_utf8_lossy(&output.stderr));
            }
        }
        output
    };
    execute("check", &baseline_manifest, &baseline_toolchain, false, "full-cold-check");
    execute("check", &candidate_manifest, &candidate_toolchain, true, "compiler-cold-check");
    let relative = "util/.telos/build/debug";
    let full = candidate.path().join(relative).join("util-0.2.0.telosc");
    let compiler = candidate.path().join(relative).join("compiler-only/util-0.2.0.telosc");
    assert!(!full.exists());
    let compiler_bytes = std::fs::read(&compiler).unwrap();
    let view = TeloscContainerView::parse(&compiler_bytes, &ValidationLimits::default()).unwrap();
    assert!(view.get_section(SectionKind::Executable).is_none());
    execute("check", &candidate_manifest, &candidate_toolchain, true, "compiler-warm-check");
    assert_eq!(std::fs::read(&compiler).unwrap(), compiler_bytes);
    let first_run = execute("run", &candidate_manifest, &candidate_toolchain, true, "check-then-run");
    assert!(String::from_utf8_lossy(&first_run.stdout).contains("app 3"));
    let full_bytes = std::fs::read(&full).unwrap();
    let view = TeloscContainerView::parse(&full_bytes, &ValidationLimits::default()).unwrap();
    assert!(view.get_section(SectionKind::Executable).is_some());
    let current = candidate.path().join("util/.telos/current");
    let snapshot = || -> std::collections::BTreeMap<OsString, Vec<u8>> {
        std::fs::read_dir(&current)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), std::fs::read(entry.path()).unwrap())
            })
            .collect()
    };
    let before = snapshot();
    assert_eq!(before.len(), 2);
    execute("check", &candidate_manifest, &candidate_toolchain, true, "run-then-check");
    assert_eq!(snapshot(), before);
    assert_eq!(std::fs::read(&full).unwrap(), full_bytes);
    let second_run = execute("run", &candidate_manifest, &candidate_toolchain, true, "run-after-check");
    assert!(String::from_utf8_lossy(&second_run.stdout).contains("app 3"));
    assert_eq!(snapshot(), before);
    assert_eq!(std::fs::read(&full).unwrap(), full_bytes);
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
    let candidate = ProcessCommand::new(env!("CARGO_BIN_EXE_archon"))
        .args(["check", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)])
        .env("TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS", "1")
        .output()
        .unwrap();
    assert!(candidate.status.success(), "{}", String::from_utf8_lossy(&candidate.stderr));
    let leaf = root.join("leaf/.telos/build/debug/leaf-0.1.0.telosc");
    let leaf_bytes = std::fs::read(&leaf).unwrap();
    assert!(root.join("util/.telos/build/debug/compiler-only/util-0.2.0.telosc").is_file());
    assert!(!root.join("util/.telos/build/debug/util-0.2.0.telosc").exists());
    assert_eq!(archon(&["check", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)]), 0);
    assert_eq!(std::fs::read(leaf).unwrap(), leaf_bytes);
    assert!(root.join("util/.telos/build/debug/util-0.2.0.telosc").is_file());
}

#[test]
fn resolution_and_selection_failures_stop_before_the_compiler() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain(scratch.path());

    // No toolchain selected: nothing is searched for.
    let no_toolchain = ProcessCommand::new(env!("CARGO_BIN_EXE_archon"))
        .args(["build", "--manifest-path", path(&manifest)])
        .env_remove("ARCHON_TOOLCHAIN")
        .status()
        .expect("run archon without toolchain");
    assert_eq!(no_toolchain.code(), Some(1));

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
    assert!(text.contains("plan: 1 of 2 catalog entries selected"), "{text}");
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
        let mut lines: Vec<_> = text.lines().filter(|line| line.contains("runtime::main::")).map(str::to_owned).collect();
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

#[test]
fn v2_synthesized_unit_test_variants_preserve_internal_visibility_and_cli_selection() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");

    let manifest = scratch.path().join("atlas/Archon.toml");
    write(
        scratch.path(),
        "atlas/Archon.toml",
        &format!(
            "[package]\nname = \"atlas\"\nnamespace = \"atlas\"\nversion = \"0.1.0\"\n\n[lib]\n\n[[bin]]\nname = \"cli\"\nentry = \"atlas.cli\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "atlas/src/.telos", "expose .math\n");
    write(
        scratch.path(),
        "atlas/src/math.telos",
        "from testkit import test\nfrom testkit.assertions import expectEqual(_, _)\n\nfn internalDouble(_ n: Int) -> Int = n * 2\n\nexport fn publicQuad(_ n: Int) -> Int = internalDouble(internalDouble(n))\n\n@test\nfn libUnitChecksInternalHelper() -> Unit {\n  expectEqual(internalDouble(21), 42)\n  System.print(\"LIB-UNIT-RAN\")\n}\n",
    );
    write(
        scratch.path(),
        "atlas/src/cli.telos",
        "from testkit import test\nfrom testkit.assertions import expectEqual(_, _)\nfrom .math import publicQuad(_)\n\n@test\nfn binUnitChecksCli() -> Unit {\n  expectEqual(publicQuad(3), 12)\n  System.print(\"BIN-UNIT-RAN\")\n}\n",
    );

    // Default `archon test` discovers and runs both lib and bin unit-test variants without [tests] or [[test]].
    let (code, all_text) = archon_output(&manifest, &toolchain, &[]);
    assert_eq!(code, Some(0), "{all_text}");
    assert!(all_text.contains("LIB-UNIT-RAN"), "{all_text}");
    assert!(all_text.contains("BIN-UNIT-RAN"), "{all_text}");
    assert!(all_text.contains("3 passed"), "{all_text}");

    let build_dir = scratch.path().join("atlas/.telos/build/debug");
    assert!(build_dir.join("dev/atlas-0.1.0/unit-lib-atlas.telosc").is_file());
    assert!(build_dir.join("dev/atlas-0.1.0/unit-bin-cli.telosc").is_file());
    assert!(!build_dir.join("atlas-0.1.0.telosc").exists(), "unit tests must not write production artifact");

    // `--lib` selects only the library unit variant (which does not reach `cli`).
    let (code, lib_text) = archon_output(&manifest, &toolchain, &["--lib"]);
    assert_eq!(code, Some(0), "{lib_text}");
    assert!(lib_text.contains("LIB-UNIT-RAN") && !lib_text.contains("BIN-UNIT-RAN"), "{lib_text}");

    // `--bin cli` selects only the binary unit variant (reaches `cli` and `.math`).
    let (code, bin_text) = archon_output(&manifest, &toolchain, &["--bin", "cli"]);
    assert_eq!(code, Some(0), "{bin_text}");
    assert!(bin_text.contains("BIN-UNIT-RAN") && bin_text.contains("2 passed"), "{bin_text}");

    // `--tests` excludes unit variants.
    let (code, tests_only) = archon_output(&manifest, &toolchain, &["--tests"]);
    assert_eq!(code, Some(0), "{tests_only}");
    assert!(!tests_only.contains("LIB-UNIT-RAN") && !tests_only.contains("BIN-UNIT-RAN"), "{tests_only}");

    // Adding an inferred integration target with `autotests = false` suppresses only integration targets.
    write(
        scratch.path(),
        "atlas/Archon.toml",
        &format!(
            "[package]\nname = \"atlas\"\nnamespace = \"atlas\"\nversion = \"0.1.0\"\nautotests = false\n\n[lib]\n\n[[bin]]\nname = \"cli\"\nentry = \"atlas.cli\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(
        scratch.path(),
        "atlas/tests/ext.telos",
        "from testkit import test\n\n@test\nfn integrationCheck() -> Unit {\n  System.print(\"INTEGRATION-RAN\")\n}\n",
    );
    let (code, autotests_off) = archon_output(&manifest, &toolchain, &[]);
    assert_eq!(code, Some(0), "{autotests_off}");
    assert!(autotests_off.contains("LIB-UNIT-RAN"), "{autotests_off}");
    assert!(autotests_off.contains("BIN-UNIT-RAN"), "{autotests_off}");
    assert!(
        !autotests_off.contains("INTEGRATION-RAN"),
        "autotests = false must suppress inferred integration targets: {autotests_off}"
    );
}

#[test]
fn v2_hypothesis_properties_run_shrink_replay_and_filter_by_kind() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    let hypothesis = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/hypothesis");

    write(
        scratch.path(),
        "props/Archon.toml",
        &format!(
            "[package]\nname = \"props\"\nnamespace = \"props\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\nhypothesis = {{ path = \"{hypothesis}\" }}\n"
        ),
    );
    write(scratch.path(), "props/src/.telos", "export fn add(_ a: Int, _ b: Int) -> Int = a + b\n");
    write(scratch.path(), "props/tests/.telos", "expose .prop_suite\n");
    write(
        scratch.path(),
        "props/tests/prop_suite.telos",
        r#"from testkit import test
from testkit.assertions import expect(_), expectEqual(_, _)
from hypothesis import assume(_), example, property, propertyOptions, propertySettings(maxExamples: _), strategy
from hypothesis.strategies import IntStrategy
from props import add(_, _)

@test
fn unitBaseline() -> Unit {
  System.print("UNIT-BASELINE-RAN")
}

@property
fn addCommutative(a: Int, b: Int) -> Unit {
  expectEqual(add(a, b), add(b, a))
}

@property
@propertyOptions(propertySettings(maxExamples: 12))
@example(0)
fn boundedNonNegative(@strategy(IntStrategy(min: 0, max: 50, shrinkTowards: 0)) n: Int) -> Unit {
  assume(n >= 0)
  expect(n <= 50)
}

@property
@propertyOptions(propertySettings(maxExamples: 8))
fn listAndOptionArbitrary(xs: List<Int>, opt: Option<Int>) -> Unit {
  expect(xs.size >= 0)
  match opt {
    Option::Some(v) => expect(v >= -1000 and v <= 1000)
    Option::None => ()
  }
}

@property
@propertyOptions(propertySettings(maxExamples: 40))
@example(10)
fn falsifiedThreshold(n: Int) -> Unit {
  expect(n < 5)
}
"#,
    );
    let manifest = scratch.path().join("props/Archon.toml");

    // `--catalog --kind property` excludes `@test` and lists all `@property` entries.
    let (code, prop_catalog) = archon_output(&manifest, &toolchain, &["--catalog", "--kind", "property"]);
    assert_eq!(code, Some(0), "{prop_catalog}");
    assert!(!prop_catalog.contains("unitBaseline"), "{prop_catalog}");
    assert!(prop_catalog.contains("addCommutative") && prop_catalog.contains("  property"), "{prop_catalog}");
    assert!(prop_catalog.contains("boundedNonNegative"), "{prop_catalog}");
    assert!(prop_catalog.contains("listAndOptionArbitrary"), "{prop_catalog}");
    assert!(prop_catalog.contains("falsifiedThreshold"), "{prop_catalog}");

    // `--kind test` runs only `@test` (and skips falsifiedThreshold).
    let (code, unit_only) = archon_output(&manifest, &toolchain, &["--kind", "test"]);
    assert_eq!(code, Some(0), "{unit_only}");
    assert!(unit_only.contains("UNIT-BASELINE-RAN"), "{unit_only}");

    // Passing properties pass under `--kind property`.
    for name in ["addCommutative", "boundedNonNegative", "listAndOptionArbitrary"] {
        let (code, out) = archon_output(&manifest, &toolchain, &["--kind", "property", "--filter", name]);
        assert_eq!(code, Some(0), "property `{name}` failed:\n{out}");
    }

    // Failing `@example` or falsified property reports failure + `hyp-v1-` replay token
    // (`falsifiedThreshold` has `@example(10)` which fails first without shrinking, or without `@example` shrinks to `5`).
    // Remove `@example` case in a separate property check: here check both failing diagnostics and `--replay` on a generated counterexample!
    write(scratch.path(), "props/tests/.telos", "expose .prop_suite\nexpose .shrink_only\n");
    write(
        scratch.path(),
        "props/tests/shrink_only.telos",
        r#"from testkit.assertions import expect(_)
from hypothesis import property, propertyOptions, propertySettings(maxExamples: _), strategy
from hypothesis.strategies import IntStrategy

@property
@propertyOptions(propertySettings(maxExamples: 50))
fn shrinkToFive(@strategy(IntStrategy(min: 0, max: 100, shrinkTowards: 0)) n: Int) -> Unit {
  expect(n < 5)
}
"#,
    );
    let (code, falsified_out) = archon_output(&manifest, &toolchain, &["--kind", "property", "--filter", "shrinkToFive", "--seed", "42"]);
    assert_ne!(code, Some(0), "expected shrinkToFive to falsify:\n{falsified_out}");
    assert!(
        falsified_out.contains("falsified with counterexample (5)"),
        "expected minimal counterexample (5):\n{falsified_out}"
    );
    let replay_token = falsified_out
        .split_whitespace()
        .find(|word| word.starts_with("hyp-v1-"))
        .expect("missing hyp-v1 replay token")
        .trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != ':' && c != ';')
        .to_string();

    let (code, replay_out) = archon_output(&manifest, &toolchain, &["--replay", &replay_token]);
    assert_ne!(code, Some(0), "expected --replay to reproduce failure:\n{replay_out}");
    assert!(
        replay_out.contains("replay reproduced failure with (5)"),
        "expected replay of (5):\n{replay_out}"
    );
    assert!(
        !replay_out.contains("UNIT-BASELINE-RAN"),
        "replay must select only the token's test id:\n{replay_out}"
    );
}

#[test]
fn v2_hypothesis_rejects_missing_arbitrary_and_bad_property_policies() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    let hypothesis = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/hypothesis");

    write(
        scratch.path(),
        "badprops/Archon.toml",
        &format!(
            "[package]\nname = \"badprops\"\nnamespace = \"badprops\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\nhypothesis = {{ path = \"{hypothesis}\" }}\n"
        ),
    );
    write(scratch.path(), "badprops/src/.telos", "export fn ping() -> Int = 1\n");
    write(scratch.path(), "badprops/tests/.telos", "expose .invalid\n");
    write(
        scratch.path(),
        "badprops/tests/invalid.telos",
        r#"from hypothesis import property

data CustomBox(value: Int)

@property
fn needsArbitrary(box: CustomBox) -> Unit {
  ()
}
"#,
    );
    let manifest = scratch.path().join("badprops/Archon.toml");
    let (code, missing_arb) = archon_output(&manifest, &toolchain, &[]);
    assert_ne!(code, Some(0), "{missing_arb}");
    assert!(missing_arb.contains("Arbitrary"), "{missing_arb}");

    write(
        scratch.path(),
        "badprops/tests/invalid.telos",
        r#"from testkit import test
from hypothesis import example

@test
@example(1)
fn badExampleOnTest() -> Unit {
  ()
}
"#,
    );
    let (code, bad_example) = archon_output(&manifest, &toolchain, &[]);
    assert_ne!(code, Some(0), "{bad_example}");
    assert!(bad_example.contains("@example"), "{bad_example}");
}

#[test]
fn v2_bench_test_context_and_failed_changed_shard_selection() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    write(
        scratch.path(),
        "benchsel/Archon.toml",
        &format!(
            "[package]\nname = \"benchsel\"\nnamespace = \"benchsel\"\nversion = \"0.1.0\"\n\n[dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n\n[lib]\n\n[tests]\nnamespace = \"benchsel_tests\"\n\n[benches]\nnamespace = \"benchsel_benches\"\n\n[[bench]]\nname = \"micro\"\nentry = \"benchsel_benches.micro\"\n",
        ),
    );
    write(scratch.path(), "benchsel/src/.telos", "export fn step(_ n: Int) -> Int {\n  n * 2 + 1\n}\n");
    write(scratch.path(), "benchsel/tests/.telos", "expose .suite\n");
    write(scratch.path(), "benchsel/benches/.telos", "expose .micro\n");
    write(
        scratch.path(),
        "benchsel/tests/suite.telos",
        r#"from testkit import test, bench, TestContext
from testkit.assertions import expect(_), expectEqual(_, _)
from benchsel import step(_)

@test
fn alphaContext() -> Unit {
  let ctx = TestContext.current
  expect(ctx.test.path[0].size > 0)
  expectEqual(ctx.run.key, "archon:benchsel::test:suite")
  expectEqual(ctx.instance.ordinal, 0)
  expect(ctx.seedRoot != 0)
}

@test
fn betaTarget() -> Unit {
  expectEqual(step(2), 999)
}

@bench
fn stepBench() -> Int {
  step(7)
}
"#,
    );
    write(
        scratch.path(),
        "benchsel/benches/micro.telos",
        r#"from testkit import bench
from benchsel import step(_)

@bench
fn microBench() -> Int {
  step(11)
}
"#,
    );
    let manifest = scratch.path().join("benchsel/Archon.toml");

    // 1. `--kind bench` executes `@bench` directly cleanly
    let (code, bench_out) = archon_output(&manifest, &toolchain, &["--kind", "bench"]);
    assert_eq!(code, Some(0), "{bench_out}");
    assert!(bench_out.contains("stepBench"), "{bench_out}");
    assert!(bench_out.contains("ns/iter"), "{bench_out}");

    // 2. `archon bench` runs standalone `@bench` registrations and `--bench micro` executes `@bench` in `[[bench]]`
    let bare_bench_cmd = std::process::Command::new(env!("CARGO_BIN_EXE_archon"))
        .args(["bench", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)])
        .output()
        .expect("run bare archon bench");
    let bare_bench_out = format!(
        "{}{}",
        String::from_utf8_lossy(&bare_bench_cmd.stdout),
        String::from_utf8_lossy(&bare_bench_cmd.stderr)
    );
    assert_eq!(bare_bench_cmd.status.code(), Some(0), "{bare_bench_out}");
    assert!(bare_bench_out.contains("stepBench"), "{bare_bench_out}");
    assert!(bare_bench_out.contains("ns/iter"), "{bare_bench_out}");

    let bench_cmd = std::process::Command::new(env!("CARGO_BIN_EXE_archon"))
        .args(["bench", "--bench", "micro", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)])
        .output()
        .expect("run archon bench --bench micro");
    let bench_cmd_out = format!("{}{}", String::from_utf8_lossy(&bench_cmd.stdout), String::from_utf8_lossy(&bench_cmd.stderr));
    assert_eq!(bench_cmd.status.code(), Some(0), "{bench_cmd_out}");
    assert!(bench_cmd_out.contains("microBench"), "{bench_cmd_out}");
    assert!(bench_cmd_out.contains("ns/iter"), "{bench_cmd_out}");

    // 3. Initial `--kind test --seed 99` passes `alphaContext` (verifying `TestContext.current`) and fails `betaTarget`
    let (code, init_out) = archon_output(&manifest, &toolchain, &["--kind", "test", "--seed", "99"]);
    assert_ne!(code, Some(0), "{init_out}");
    assert!(init_out.contains("1 passed, 1 failed"), "{init_out}");

    // 4. `--failed` re-runs only `betaTarget`
    let (code, failed_only) = archon_output(&manifest, &toolchain, &["--failed"]);
    assert_ne!(code, Some(0), "{failed_only}");
    assert!(failed_only.contains("plan: 1 of 3 catalog entries selected"), "{failed_only}");
    assert!(failed_only.contains("0 passed, 1 failed"), "{failed_only}");

    // 5. Fix `betaTarget`, run `--failed` (passes and clears failure history)
    write(
        scratch.path(),
        "benchsel/tests/suite.telos",
        r#"from testkit import test, bench, TestContext
from testkit.assertions import expect(_), expectEqual(_, _)
from benchsel import step(_)

@test
fn alphaContext() -> Unit {
  let ctx = TestContext.current
  expect(ctx.test.path[0].size > 0)
  expectEqual(ctx.run.key, "archon:benchsel::test:suite")
  expectEqual(ctx.instance.ordinal, 0)
  expect(ctx.seedRoot != 0)
}

@test
fn betaTarget() -> Unit {
  expectEqual(step(2), 5)
}

@bench
fn stepBench() -> Int {
  step(7)
}
"#,
    );
    let (code, fixed_failed) = archon_output(&manifest, &toolchain, &["--failed"]);
    assert_eq!(code, Some(0), "{fixed_failed}");
    assert!(fixed_failed.contains("1 passed, 0 failed"), "{fixed_failed}");

    let (code, empty_failed) = archon_output(&manifest, &toolchain, &["--failed"]);
    assert_eq!(code, Some(0), "{empty_failed}");
    assert!(empty_failed.contains("0 passed, 0 failed"), "{empty_failed}");

    // 6. Full passing run establishes `ArtifactIdentity` baseline, then `--changed` skips unchanged target
    let (code, full_pass) = archon_output(&manifest, &toolchain, &["--seed", "99"]);
    assert_eq!(code, Some(0), "{full_pass}");
    assert!(full_pass.contains("2 passed, 0 failed"), "{full_pass}");

    let (code, changed_skip) = archon_output(&manifest, &toolchain, &["--changed"]);
    assert_eq!(code, Some(0), "{changed_skip}");
    assert!(changed_skip.contains("unchanged (skipped by --changed)"), "{changed_skip}");

    // 7. Modifying library dependency invalidates `ArtifactIdentity` so `--changed` re-runs
    write(
        scratch.path(),
        "benchsel/src/.telos",
        "export fn step(_ n: Int) -> Int {\n  n * 2 + 1\n}\n\nexport fn extra() -> Int {\n  42\n}\n",
    );
    let (code, changed_rerun) = archon_output(&manifest, &toolchain, &["--changed", "--seed", "99"]);
    assert_eq!(code, Some(0), "{changed_rerun}");
    assert!(changed_rerun.contains("2 passed, 0 failed"), "{changed_rerun}");

    // 8. `--shard 1/2` and `--shard 2/2` cleanly partition the 2 `@test` entries
    let (code1, shard1) = archon_output(&manifest, &toolchain, &["--kind", "test", "--seed", "99", "--shard", "1/2"]);
    let (code2, shard2) = archon_output(&manifest, &toolchain, &["--kind", "test", "--seed", "99", "--shard", "2/2"]);
    assert_eq!(code1, Some(0), "{shard1}");
    assert_eq!(code2, Some(0), "{shard2}");
    assert!(shard1.contains("plan: 1 of 3 catalog entries selected"), "{shard1}");
    assert!(shard2.contains("plan: 1 of 3 catalog entries selected"), "{shard2}");
}

#[test]
fn unknown_explicit_id_fails_before_any_test_executes_or_mutates_state() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    write(scratch.path(), "ws/Archon.toml", "[workspace]\nmembers = [\"packages/*\"]\n");
    write(
        scratch.path(),
        "ws/packages/alpha/Archon.toml",
        &format!(
            "[package]\nname = \"alpha\"\nnamespace = \"alpha\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "ws/packages/alpha/src/.telos", "expose .checks\n");
    write(
        scratch.path(),
        "ws/packages/alpha/src/checks.telos",
        "from testkit import test\nfrom testkit.assertions import expectEqual(_, _)\n\n@test\nfn alphaFails() -> Unit {\n  System.print(\"ALPHA-EXECUTED\")\n  expectEqual(1, 2)\n}\n\n@test\nfn alphaPasses() -> Unit {\n  System.print(\"ALPHA-PASS-EXECUTED\")\n}\n",
    );
    write(
        scratch.path(),
        "ws/packages/beta/Archon.toml",
        &format!(
            "[package]\nname = \"beta\"\nnamespace = \"beta\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "ws/packages/beta/src/.telos", "expose .checks\n");
    write(
        scratch.path(),
        "ws/packages/beta/src/checks.telos",
        "from testkit import test\n\n@test\nfn betaPasses() -> Unit {\n  System.print(\"BETA-EXECUTED\")\n}\n",
    );
    let ws_manifest = scratch.path().join("ws/Archon.toml");

    // Seed TestStateStore with an initial failing run (`alphaFails` recorded in failed_ids).
    let (init_code, init_out) = archon_output(&ws_manifest, &toolchain, &["--workspace"]);
    assert_ne!(init_code, Some(0), "{init_out}");
    assert!(init_out.contains("ALPHA-EXECUTED"), "{init_out}");
    let state_path = scratch.path().join("ws/.telos/test-state/state-v2.json");
    let before_state = std::fs::read(&state_path).expect("state-v2.json written after initial run");

    let (_, catalog_out) = archon_output(&ws_manifest, &toolchain, &["--workspace", "--catalog"]);
    let alpha_pass_id = catalog_out
        .lines()
        .find(|line| line.contains("::alphaPasses"))
        .and_then(|line| line.split("  ").nth(1))
        .expect("alphaPasses id in catalog")
        .to_owned();

    // Combining a valid ID in an earlier workspace member with an unknown ID must fail
    // during global planning before any test body runs or TestStateStore is mutated.
    let unknown_id = "f".repeat(32);
    let (err_code, err_out) = archon_output(&ws_manifest, &toolchain, &["--workspace", "--id", &alpha_pass_id, "--id", &unknown_id]);
    assert_ne!(err_code, Some(0), "{err_out}");
    assert!(err_out.contains(&unknown_id), "expected unknown id error: {err_out}");
    assert!(
        !err_out.contains("ALPHA-PASS-EXECUTED") && !err_out.contains("ALPHA-EXECUTED") && !err_out.contains("BETA-EXECUTED"),
        "no test body may execute when any explicit --id is unknown: {err_out}"
    );
    let after_state = std::fs::read(&state_path).expect("state-v2.json still present");
    assert_eq!(before_state, after_state, "TestStateStore must not be mutated when planning fails");
}

#[test]
fn mixed_modern_and_legacy_explicit_id_reports_no_catalog_before_execution() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    write(scratch.path(), "ws/Archon.toml", "[workspace]\nmembers = [\"packages/*\"]\n");
    write(
        scratch.path(),
        "ws/packages/modern/Archon.toml",
        &format!(
            "[package]\nname = \"modern\"\nnamespace = \"modern\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "ws/packages/modern/src/.telos", "expose .checks\n");
    write(
        scratch.path(),
        "ws/packages/modern/src/checks.telos",
        "from testkit import test\n\n@test\nfn modernTest() -> Unit {\n  System.print(\"MODERN-EXECUTED\")\n}\n",
    );
    write(
        scratch.path(),
        "ws/packages/legacy/Archon.toml",
        &format!(
            "[package]\nname = \"legacy\"\nnamespace = \"legacy\"\nversion = \"0.1.0\"\n\n[lib]\n\n[tests]\nnamespace = \"legacy_tests\"\npath = \"tests/src\"\n\n[[test]]\nname = \"runtime\"\nentry = \"legacy_tests.main\"\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "ws/packages/legacy/src/.telos", "export fn ok() -> Int { 1 }\n");
    write(scratch.path(), "ws/packages/legacy/tests/src/.telos", "expose .main\n");
    write(
        scratch.path(),
        "ws/packages/legacy/tests/src/main.telos",
        "from testkit.suite import Suite\nfrom testkit.harness import Harness\n\nlet suite = Suite(\"legacy\")\nsuite.case(\"smoke\", || { System.print(\"LEGACY-EXECUTED\") })\nlet harness = Harness()\nharness.register(suite)\nharness.run\n",
    );

    let ws_manifest = scratch.path().join("ws/Archon.toml");
    let unknown_id = "e".repeat(32);
    let (code, output) = archon_output(&ws_manifest, &toolchain, &["--workspace", "--id", &unknown_id]);
    assert_ne!(code, Some(0), "{output}");
    assert!(
        output.contains("has no test catalog"),
        "expected uncataloged legacy target error instead of claiming global unknown id: {output}"
    );
    assert!(
        !output.contains("MODERN-EXECUTED") && !output.contains("LEGACY-EXECUTED"),
        "no target may execute before global explicit-id validation succeeds: {output}"
    );
}

#[test]
fn workspace_sharding_partitions_across_v2_and_source_lanes_deterministically() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    write(scratch.path(), "ws/Archon.toml", "[workspace]\nmembers = [\"packages/*\"]\n");
    write(
        scratch.path(),
        "ws/packages/unitpkg/Archon.toml",
        &format!(
            "[package]\nname = \"unitpkg\"\nnamespace = \"unitpkg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\n"
        ),
    );
    write(scratch.path(), "ws/packages/unitpkg/src/.telos", "expose .checks\n");
    write(
        scratch.path(),
        "ws/packages/unitpkg/src/checks.telos",
        "from testkit import test\n\n@test\nfn first() -> Unit { () }\n",
    );
    write(scratch.path(), "ws/packages/unitpkg/tests/source/pass/fixture.toml", "mode = \"pass\"\n");
    write(scratch.path(), "ws/packages/unitpkg/tests/source/pass/src/.telos", "expose .main\n");
    write(scratch.path(), "ws/packages/unitpkg/tests/source/pass/src/main.telos", "const x: Int = 1\n");

    let ws_manifest = scratch.path().join("ws/Archon.toml");
    let (code1, out1) = archon_output(&ws_manifest, &toolchain, &["--workspace", "--shard", "1/2"]);
    let (code2, out2) = archon_output(&ws_manifest, &toolchain, &["--workspace", "--shard", "2/2"]);
    assert_eq!(code1, Some(0), "{out1}");
    assert_eq!(code2, Some(0), "{out2}");
    assert!(
        out1.contains("lib: 1 passed") && out1.contains("source: 0 passed, 0 failed, 0 skipped, 1 filtered out"),
        "{out1}"
    );
    assert!(
        out2.contains("lib: 0 passed, 0 failed, 0 skipped, 1 filtered out") && out2.contains("source: 1 passed"),
        "{out2}"
    );
}

#[test]
fn workspace_inspection_replay_validation_and_bench_test_history_isolation() {
    let scratch = tempfile::tempdir().expect("scratch");
    let toolchain = toolchain(scratch.path());
    let testkit = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/testkit");
    let hypothesis = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/hypothesis");
    write(
        scratch.path(),
        "pkg/Archon.toml",
        &format!(
            "[package]\nname = \"pkg\"\nnamespace = \"pkg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dev-dependencies]\ntestkit = {{ path = \"{testkit}\" }}\nhypothesis = {{ path = \"{hypothesis}\" }}\n"
        ),
    );
    write(scratch.path(), "pkg/src/.telos", "expose .checks\n");
    write(
        scratch.path(),
        "pkg/src/checks.telos",
        r#"from testkit import bench, skip, test
from hypothesis import property

@test
fn alpha() -> Unit { () }

@test
fn beta() -> Unit { () }

@bench
fn microBench() -> Int { 1 }

@property
@skip("skipped prop")
fn skippedProp(_ x: Int) -> Unit { () }
"#,
    );
    let manifest = scratch.path().join("pkg/Archon.toml");

    // ARC-01: --list and --catalog run through the canonical planner (--shard, --id validation).
    let (code_list_1, out_list_1) = archon_output(&manifest, &toolchain, &["--list", "--shard", "1/2"]);
    let (code_list_2, out_list_2) = archon_output(&manifest, &toolchain, &["--list", "--shard", "2/2"]);
    assert_eq!(code_list_1, Some(0), "{out_list_1}");
    assert_eq!(code_list_2, Some(0), "{out_list_2}");
    let lines_1: Vec<&str> = out_list_1.lines().filter(|line| line.contains("pkg::")).collect();
    let lines_2: Vec<&str> = out_list_2.lines().filter(|line| line.contains("pkg::")).collect();
    assert_eq!(
        lines_1.len() + lines_2.len(),
        3,
        "shards must partition all 3 test/property entries: 1={lines_1:?} 2={lines_2:?}"
    );
    for line in &lines_1 {
        assert!(!lines_2.contains(line), "shards must not overlap: {line}");
    }

    let (code_cat, out_cat) = archon_output(&manifest, &toolchain, &["--catalog"]);
    assert_eq!(code_cat, Some(0), "{out_cat}");
    let alpha_id = out_cat
        .lines()
        .find(|line| line.contains("alpha()"))
        .and_then(|line| line.split_whitespace().nth(1))
        .expect("alpha id in --catalog")
        .to_string();
    let skipped_prop_id = out_cat
        .lines()
        .find(|line| line.contains("skippedProp"))
        .and_then(|line| line.split_whitespace().nth(1))
        .expect("skippedProp id in --catalog")
        .to_string();

    let unknown_id = "f".repeat(32);
    let (code_bad_list_id, out_bad_list_id) = archon_output(&manifest, &toolchain, &["--list", "--id", &unknown_id]);
    assert_ne!(code_bad_list_id, Some(0), "--list --id unknown must fail: {out_bad_list_id}");

    // ARC-02: strict replay token grammar, option conflicts, non-property rejection, skipped-property rejection.
    let bad_token = format!("hyp-v1-{skipped_prop_id}-badtoken");
    let (code_bad_token, out_bad_token) = archon_output(&manifest, &toolchain, &["--replay", &bad_token]);
    assert_ne!(code_bad_token, Some(0), "malformed replay choice payload must fail: {out_bad_token}");

    let non_prop_token = format!("hyp-v1-{alpha_id}-i:1:0:10:0");
    let (code_non_prop, out_non_prop) = archon_output(&manifest, &toolchain, &["--replay", &non_prop_token]);
    assert_ne!(code_non_prop, Some(0), "replaying a non-property @test must fail: {out_non_prop}");
    assert!(out_non_prop.contains("not a `@property`"), "{out_non_prop}");

    let skipped_token = format!("hyp-v1-{skipped_prop_id}-i:1:0:10:0");
    let (code_skipped, out_skipped) = archon_output(&manifest, &toolchain, &["--replay", &skipped_token]);
    assert_ne!(code_skipped, Some(0), "replaying a skipped @property must fail: {out_skipped}");
    assert!(out_skipped.contains("skipped"), "{out_skipped}");

    let (code_shard_conflict, out_shard_conflict) = archon_output(&manifest, &toolchain, &["--replay", &skipped_token, "--shard", "1/2"]);
    assert_ne!(code_shard_conflict, Some(0), "--replay with --shard must fail: {out_shard_conflict}");

    let (code_id_conflict, out_id_conflict) = archon_output(&manifest, &toolchain, &["--replay", &skipped_token, "--id", &alpha_id]);
    assert_ne!(code_id_conflict, Some(0), "--replay with conflicting --id must fail: {out_id_conflict}");

    // ARC-03: passing `archon bench` must NOT satisfy `archon test --changed`.
    let bench_out = std::process::Command::new(env!("CARGO_BIN_EXE_archon"))
        .args(["bench", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain)])
        .output()
        .expect("run archon bench");
    let bench_text = format!("{}{}", String::from_utf8_lossy(&bench_out.stdout), String::from_utf8_lossy(&bench_out.stderr));
    assert_eq!(bench_out.status.code(), Some(0), "archon bench should pass: {bench_text}");
    assert!(bench_text.contains("1 passed"), "{bench_text}");

    let (code_changed_after_bench, out_changed_after_bench) = archon_output(&manifest, &toolchain, &["--changed"]);
    assert_eq!(code_changed_after_bench, Some(0), "{out_changed_after_bench}");
    assert!(
        out_changed_after_bench.contains("2 passed") && !out_changed_after_bench.contains("skipped by --changed"),
        "passing bench must not cause `archon test --changed` to skip tests: {out_changed_after_bench}"
    );

    for mode in ["--list", "--catalog"] {
        let (code, output) = archon_output(&manifest, &toolchain, &[mode, "--changed"]);
        assert_eq!(code, Some(0), "{output}");
        assert!(
            !output
                .lines()
                .any(|line| line.contains("alpha()") || line.contains("beta()") || line.contains("skippedProp")),
            "{mode} --changed must not select an unchanged passing target: {output}"
        );
    }

    let (code_changed_second, out_changed_second) = archon_output(&manifest, &toolchain, &["--changed"]);
    assert_eq!(code_changed_second, Some(0), "{out_changed_second}");
    assert!(
        out_changed_second.contains("skipped by --changed"),
        "second `archon test --changed` after passing test run should skip unchanged target: {out_changed_second}"
    );
}

#[cfg(feature = "perf-observability")]
#[test]
fn standalone_check_revalidates_before_skipping_dependency_freezes() {
    use archon::build::{Builder, ResidentToolchain, RootRequest, StandaloneCheck};
    use telos_core::toolchain::{BuildAction, CheckDisposition::*};
    use telos_observability::{ObservabilityLevel, PerfPhase::*, PerfRecorder, PerfRunMetadata};

    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let manifest = app_with_path_dependency(root);
    write(
        root,
        "leaf/Archon.toml",
        "[package]\nname = \"leaf\"\nnamespace = \"leaf\"\nversion = \"0.1.0\"\n[lib]\n",
    );
    write(root, "leaf/src/.telos", "expose .key\n");
    write(root, "leaf/src/key.telos", UTIL_KEY);
    let util_manifest = std::fs::read_to_string(root.join("util/Archon.toml")).unwrap() + "\n[dependencies]\nleaf = { path = \"../leaf\" }\n";
    write(root, "util/Archon.toml", &util_manifest);
    let directory = toolchain(root);
    let resident = ResidentToolchain::load(&directory).unwrap();
    let output = root.join("out");
    let new_owner = || StandaloneCheck::new(&resident, manifest.clone(), output.clone());
    let mut owner = new_owner();
    let main = root.join("app/src/main.telos");
    let original = std::fs::read_to_string(&main).unwrap() + "class Main { edited() -> Int { 1 } }\nexport Main\n";
    std::fs::write(&main, &original).unwrap();
    let edit = original.replace("Int { 1 }", "Int { 4 }");
    write(root, "app/src/.telos", "expose .main\nexpose .sibling\n");
    let sibling = |value| {
        write(
            root,
            "app/src/sibling.telos",
            &format!("class Sibling {{ untouched() -> Int {{ {value} }} }}\nexport Sibling\n"),
        )
    };
    sibling(1);
    let projection = root.join("util/.telos/build/debug/util-0.2.0.telosc");
    let check = |owner: &mut StandaloneCheck<'_>, expected| {
        let recorder = PerfRecorder::new(PerfRunMetadata::new("archon-standalone", ObservabilityLevel::Detailed));
        let start = std::time::Instant::now();
        let result = {
            let _guard = recorder.context().install_current_thread();
            owner.check(None)
        };
        let elapsed = start.elapsed();
        let report = recorder.report();
        let count = |phase| report.spans.iter().filter(|span| span.phase == phase).count();
        eprintln!(
            "{result:?} {elapsed:?} freezes={} admissions={} decodes={} generations={} validations={} imports={} updates={} providers={}",
            count(PackageGraphRealization),
            count(ArtifactAdmissionSet),
            count(ArtifactAdmissionDecode),
            count(ArtifactAdmissionSemanticGeneration),
            count(PackageExecutableValidate),
            count(UniverseArtifactSemanticImport),
            count(SemanticUpdate),
            count(CallableBodyChecker)
        );
        assert_eq!(result.as_ref().ok().copied(), expected);
        if matches!(expected, Some(Exact | Updated) | None) {
            for phase in [
                PackageGraphRealization,
                ArtifactAdmissionSet,
                ArtifactAdmissionDecode,
                ArtifactAdmissionSemanticGeneration,
                PackageExecutableValidate,
                UniverseArtifactExecutableValidate,
                UniverseArtifactSemanticImport,
                ArchonUniverseLoad,
            ] {
                assert_eq!(count(phase), 0, "repeated {phase:?}");
            }
        }
        if expected == Some(Exact) {
            assert_eq!(count(SemanticUpdate) + count(CallableBodyChecker) + count(PackageCapture), 0);
        }
        assert!(!output.exists());
        for dir in ["current", "generations", "objects", "build"] {
            let path = root.join("app/.telos").join(dir);
            assert!(
                !path.exists() || std::fs::read_dir(&path).unwrap().next().is_none(),
                "check published in {path:?}"
            );
        }
        if expected == Some(Updated) {
            assert_eq!(count(SemanticUpdate), 1);
            assert!(count(CallableBodyChecker) > 0);
        }
        result.err().map(|error| error.to_string())
    };
    let ordinary = archon::toolchain::Toolchain::load(&directory).unwrap();
    let run = |action| {
        let graph = ProjectGraph::load(&manifest).unwrap();
        let target = archon::target::select_build_target(&graph.nodes[graph.root()].manifest, None).unwrap();
        Builder::new(&ordinary, &graph, output.clone()).run(&RootRequest { action, target })
    };
    check(&mut owner, Some(Initialized));
    let bytes = std::fs::read(&projection).unwrap();
    check(&mut owner, Some(Exact));
    std::fs::write(&main, &edit).unwrap();
    check(&mut owner, Some(Updated));
    std::fs::write(&main, "let broken: Int = \"wrong\"\n").unwrap();
    let error = check(&mut owner, None).unwrap();
    assert_eq!(error, run(BuildAction::Check).err().unwrap().to_string());
    std::fs::write(&main, &edit).unwrap();
    sibling(2);
    check(&mut owner, Some(Initialized));
    sibling(1);
    std::fs::write(&main, &original).unwrap();
    check(&mut owner, Some(Updated));
    for broken in [None, Some(&bytes[..64])] {
        if let Some(partial) = broken {
            std::fs::write(&projection, partial).unwrap();
        } else {
            std::fs::remove_file(&projection).unwrap();
        }
        check(&mut owner, Some(Initialized));
        assert_eq!(std::fs::read(&projection).unwrap(), bytes);
    }
    let current = std::fs::read_dir(root.join("util/.telos/current")).unwrap().next().unwrap().unwrap().path();
    let pointer = std::fs::read(&current).unwrap();
    std::fs::write(&current, "0".repeat(64)).unwrap();
    check(&mut owner, Some(Initialized));
    assert_eq!(std::fs::read(&current).unwrap(), pointer);
    write(root, "util/src/key.telos", &UTIL_KEY.replace("_n = n", "_n = n + 1"));
    check(&mut owner, Some(Initialized));
    assert_ne!(std::fs::read(&projection).unwrap(), bytes);
    check(&mut owner, Some(Exact));
    let prior = std::fs::read(&projection).unwrap();
    let state = telos_core::incremental::PackageStateDir::open(&root.join("util/.telos")).unwrap();
    // Hold the second package lock until the first package has completed
    // its scan. A competing publisher then rolls the leaf pointer back to a
    // real prior generation. The post-check pass must reject the mixed view.
    let leaf = telos_core::incremental::PackageStateDir::open(&root.join("leaf/.telos")).unwrap();
    let profile = std::fs::read_dir(leaf.root().join("current")).unwrap().next().unwrap().unwrap().file_name();
    let profile = profile.to_str().unwrap();
    let earlier = leaf.read_current(profile).unwrap();
    write(root, "leaf/src/key.telos", &UTIL_KEY.replace("_n = n", "_n = n + 2"));
    check(&mut owner, Some(Initialized));
    let latest = leaf.read_current(profile).unwrap();
    assert_ne!(earlier, latest);
    let index = leaf.sources_index_path();
    let wait_for_scan = |path: &Path| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !path.exists() {
            assert!(std::time::Instant::now() < deadline, "scan never started for {path:?}");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    for cancel_scan in [true, false] {
        std::fs::remove_file(&index).unwrap();
        let token = telos_semantic::db::CancellationToken::new();
        std::thread::scope(|scope| {
            let gate = state.lock().unwrap();
            let leaf = &leaf;
            let index = &index;
            let signal = token.clone();
            let publisher = scope.spawn(move || {
                wait_for_scan(index);
                let _lock = leaf.lock().unwrap();
                if cancel_scan {
                    signal.cancel();
                } else {
                    leaf.write_current(profile, &earlier).unwrap();
                }
                drop(gate);
            });
            if cancel_scan {
                let error = owner.check_cancellable(None, &token).unwrap_err();
                assert!(error.to_string().contains("standalone check cancelled"), "{error}");
            } else {
                check(&mut owner, Some(Initialized));
            }
            publisher.join().unwrap();
        });
        check(&mut owner, Some(Exact));
    }
    // Move the gates from util to leaf and back. The second leaf scan
    // starts only after the failed root edit has produced a diagnostic.
    let util_index = state.sources_index_path();
    std::fs::remove_file(&index).unwrap();
    std::fs::remove_file(&util_index).unwrap();
    std::fs::write(&main, "let broken: Int = \"wrong\"\n").unwrap();
    std::thread::scope(|scope| {
        let first_gate = state.lock().unwrap();
        let (leaf, state, main, original) = (&leaf, &state, &main, &original);
        let writer = scope.spawn(move || {
            wait_for_scan(&index);
            let second_gate = leaf.lock().unwrap();
            std::fs::remove_file(&index).unwrap();
            drop(first_gate);
            wait_for_scan(&util_index);
            let final_gate = state.lock().unwrap();
            drop(second_gate);
            wait_for_scan(&index);
            std::fs::write(main, original).unwrap();
            drop(final_gate);
        });
        check(&mut owner, Some(Initialized));
        writer.join().unwrap();
    });
    assert_eq!(leaf.read_current(profile), Some(latest));
    check(&mut owner, Some(Exact));
    // An in-place private edit can preserve every stat hint.
    let leaf_path = root.join("leaf/src/key.telos");
    let metadata = std::fs::metadata(&leaf_path).unwrap();
    let replacement = UTIL_KEY.replace("_n = n", "_n = n + 3");
    assert_eq!(metadata.len(), replacement.len() as u64);
    std::fs::write(&leaf_path, replacement).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&leaf_path)
        .unwrap()
        .set_modified(metadata.modified().unwrap())
        .unwrap();
    let changed = std::fs::metadata(&leaf_path).unwrap();
    assert_eq!(metadata.modified().unwrap(), changed.modified().unwrap());
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::MetadataExt::ino(&metadata), std::os::unix::fs::MetadataExt::ino(&changed));
    check(&mut owner, Some(Initialized));
    assert_ne!(leaf.read_current(profile), Some(latest));
    check(&mut owner, Some(Exact));
    write(root, "leaf/src/key.telos", UTIL_KEY);
    check(&mut owner, Some(Initialized));
    assert_eq!(std::fs::read(&projection).unwrap(), prior);
    let object = state.object_path(&telos_compiler_artifact::digest::ArtifactDigest::digest(&prior));
    assert_eq!(std::fs::read(&object).unwrap(), prior);
    std::fs::write(&object, &prior[..32]).unwrap();
    check(&mut owner, Some(Initialized));
    assert_eq!(std::fs::read(&object).unwrap(), prior);
    write(root, "util/Archon.toml", &util_manifest.replace("leaf = {", "renamed = {"));
    check(&mut owner, Some(Initialized));
    check(&mut owner, Some(Exact));
    #[cfg(unix)]
    {
        let before_retarget = std::fs::read(&projection).unwrap();
        let key = root.join("util/src/key.telos");
        let saved = root.join("util/src/saved-source");
        std::fs::rename(&key, &saved).unwrap();
        std::os::unix::fs::symlink(&saved, &key).unwrap();
        check(&mut owner, Some(Cold));
        std::fs::remove_file(&key).unwrap();
        let alternative = root.join("util/src/alternative-source");
        std::fs::write(&alternative, UTIL_KEY).unwrap();
        std::os::unix::fs::symlink(&alternative, &key).unwrap();
        check(&mut owner, Some(Cold));
        assert_ne!(std::fs::read(&projection).unwrap(), before_retarget);
        std::fs::remove_file(&key).unwrap();
        std::fs::rename(saved, key).unwrap();
    }
    let definition = std::fs::read(directory.join("toolchain.toml")).unwrap();
    std::fs::write(directory.join("toolchain.toml"), "invalid").unwrap();
    assert!(matches!(owner.check(None), Err(archon::cli::ArchonError::Toolchain(_))));
    std::fs::write(directory.join("toolchain.toml"), definition).unwrap();
    check(&mut new_owner(), Some(Initialized));
    let artifact = run(BuildAction::Build).unwrap().artifact.unwrap();
    let before = std::fs::read(&artifact).unwrap();
    assert_eq!(owner.check(None).unwrap(), Cold);
    assert_eq!(std::fs::read(&artifact).unwrap(), before);
}

#[cfg(feature = "perf-observability")]
#[test]
#[ignore = "real Ecom closure with pinned full Universe"]
fn standalone_check_ecom_retains_the_admitted_prefix_across_body_edits() {
    use archon::build::{ResidentToolchain, StandaloneCheck};
    use std::fs;
    use telos_core::toolchain::CheckDisposition::*;
    use telos_observability::{ObservabilityLevel, PerfPhase::*, PerfRecorder, PerfRunMetadata};

    fn copy_sources(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let destination = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_sources(&entry.path(), &destination);
            } else {
                fs::copy(entry.path(), destination).unwrap();
            }
        }
    }

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    for package in ["examples/ecom", "packages/testkit", "packages/hypothesis", "packages/measure"] {
        let path = root.join(package);
        copy_sources(&repo.join(package).join("src"), &path.join("src"));
        fs::copy(repo.join(package).join("Archon.toml"), path.join("Archon.toml")).unwrap();
    }
    let tool = root.join("toolchain");
    fs::create_dir_all(tool.join("artifacts")).unwrap();
    for file in ["toolchain.toml", "artifacts/universe.telosc"] {
        fs::copy(repo.join(file), tool.join(file)).unwrap();
    }
    let initial = std::time::Instant::now();
    let resident = ResidentToolchain::load(&tool).unwrap();
    eprintln!("Ecom toolchain load {:?}", initial.elapsed());
    let manifest = root.join("examples/ecom/Archon.toml");
    let mut owner = StandaloneCheck::new(&resident, manifest, root.join("target"));
    let source = root.join("examples/ecom/src/manufacturing.telos");
    let original = fs::read_to_string(&source).unwrap();
    let edited = original.replacen("units.units <= 0", "units.units < 1", 1);
    assert_ne!(original, edited);
    for (step, input, expected) in [
        ("first", &original, Initialized),
        ("exact", &original, Exact),
        ("body", &edited, Updated),
        ("edited-exact", &edited, Exact),
        ("revert", &original, Updated),
    ] {
        if matches!(expected, Updated) {
            fs::write(&source, input).unwrap();
        }
        let recorder = PerfRecorder::new(PerfRunMetadata::new(step, ObservabilityLevel::Detailed));
        let start = std::time::Instant::now();
        let result = {
            let _guard = recorder.context().install_current_thread();
            owner.check(None).unwrap()
        };
        let elapsed = start.elapsed();
        let report = recorder.report();
        let count = |phase| report.spans.iter().filter(|s| s.phase == phase).count();
        let millis = |phase| report.spans.iter().filter(|s| s.phase == phase).map(|s| s.duration_ns).sum::<u64>() as f64 / 1e6;
        eprintln!(
            "Ecom {step} {result:?} wall={elapsed:?} graphs={} admissions={} decodes={} generations={} validations={} imports={} updates={} providers={} discovery_ms={:.3} update_ms={:.3}",
            count(PackageGraphRealization),
            count(ArtifactAdmissionSet),
            count(ArtifactAdmissionDecode),
            count(ArtifactAdmissionSemanticGeneration),
            count(PackageExecutableValidate),
            count(UniverseArtifactSemanticImport),
            count(SemanticUpdate),
            count(CallableBodyChecker),
            millis(SourceDiscovery),
            millis(SemanticUpdate)
        );
        assert_eq!(result, expected);
        assert!(!root.join("target").exists());
        if expected != Initialized {
            for phase in [
                PackageGraphRealization,
                ArtifactAdmissionSet,
                ArtifactAdmissionDecode,
                ArtifactAdmissionSemanticGeneration,
                PackageExecutableValidate,
                UniverseArtifactExecutableValidate,
                UniverseArtifactSemanticImport,
                ArchonUniverseLoad,
            ] {
                assert_eq!(count(phase), 0, "{step} repeated {phase:?}");
            }
        }
        if expected == Exact {
            assert_eq!(count(SemanticUpdate) + count(CallableBodyChecker) + count(PackageCapture), 0);
        }
        if expected == Updated {
            assert_eq!(count(SemanticUpdate), 1);
            assert!(count(CallableBodyChecker) > 0);
            let by_id = report.spans.iter().map(|span| (span.id, span)).collect::<std::collections::BTreeMap<_, _>>();
            for span in report.spans.iter().filter(|span| span.phase == CallableBodyChecker) {
                let mut parent = span;
                while parent.phase != CallableBodyRequest {
                    parent = by_id[&parent.parent_id.expect("checker owner")];
                }
                eprintln!("{step} checker_ns={} tags={:?}", span.duration_ns, parent.tags);
            }
        }
    }
}

#[test]
fn standalone_check_rechecks_framework_receipt_presence() {
    use archon::build::{ResidentToolchain, StandaloneCheck};
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_core::toolchain::CheckDisposition::*;

    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let manifest = app_with_path_dependency(root);
    write(
        root,
        "util/Archon.toml",
        "[package]\nname = \"testkit\"\nnamespace = \"testkit\"\nversion = \"0.2.0\"\n[lib]\n",
    );
    let directory = toolchain(root);
    let resident = ResidentToolchain::load(&directory).unwrap();
    let mut owner = StandaloneCheck::new(&resident, manifest, root.join("target"));
    assert_eq!(owner.check(None).unwrap(), Initialized);
    assert_eq!(owner.check(None).unwrap(), Exact);
    let bytes = std::fs::read(root.join("util/.telos/build/debug/testkit-0.2.0.telosc")).unwrap();
    let digest = TeloscContainerView::parse(&bytes, &ValidationLimits::default())
        .unwrap()
        .header()
        .artifact_digest;
    // The fixture owns a disposable toolchain. Toggle only its receipt file.
    let universe = std::fs::read(universe_path()).unwrap();
    let scope = TeloscContainerView::parse(&universe, &ValidationLimits::default())
        .unwrap()
        .header()
        .artifact_digest;
    let receipt = directory
        .join(".telos/testing-framework-receipts-v1")
        .join(scope.to_string())
        .join("testkit")
        .join(digest.to_string());
    std::fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    std::fs::write(&receipt, []).unwrap();
    assert_eq!(owner.check(None).unwrap(), Initialized);
    assert_eq!(owner.check(None).unwrap(), Exact);
    std::fs::remove_file(receipt).unwrap();
    assert_eq!(owner.check(None).unwrap(), Initialized);
    assert_eq!(owner.check(None).unwrap(), Exact);
}
