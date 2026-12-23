use archon::source_test::fixture::discover_fixtures;
use archon::source_test::matcher::Mismatch;
use archon::source_test::outcome::SourceOutcome;
use archon::source_test::run_source_fixtures;
use archon::toolchain::Toolchain;
use std::path::{Path, PathBuf};

fn load_test_toolchain() -> (tempfile::TempDir, Toolchain) {
    let scratch = tempfile::tempdir().expect("tempdir");
    let toolchain_dir = scratch.path().join("toolchain");
    std::fs::create_dir_all(&toolchain_dir).expect("create toolchain dir");
    let universe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    std::fs::write(
        toolchain_dir.join("toolchain.toml"),
        format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe.display()
        ),
    )
    .expect("write toolchain.toml");
    let toolchain = Toolchain::load(&toolchain_dir).expect("load toolchain");
    (scratch, toolchain)
}

#[test]
fn discovers_fixtures_before_compiling() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/source_fixtures");
    let discovered = discover_fixtures("source_fixtures", "0.1.0", &root).expect("discover source fixtures");
    let names: Vec<String> = discovered.iter().map(|f| f.test_id.filter_name()).collect();
    assert!(names.contains(&"source_fixtures::source::pass/trivial-program".to_string()));
    assert!(names.contains(&"source_fixtures::source::dogfood/initializer-mismatch".to_string()));
    assert!(names.contains(&"source_fixtures::source::dogfood/return-mismatch".to_string()));
    assert!(names.contains(&"source_fixtures::source::dogfood/generic-constraint-unsatisfied".to_string()));
    assert!(names.contains(&"source_fixtures::source::dogfood/warning-policy".to_string()));
    for fix in &discovered {
        assert!(
            fix.validated.is_ok(),
            "fixture {} failed validation: {:?}",
            fix.test_id.filter_name(),
            fix.validated
        );
    }
}

#[test]
fn runs_all_dogfood_and_pass_fixtures() {
    let (_scratch, toolchain) = load_test_toolchain();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/source_fixtures");
    let results = run_source_fixtures("source_fixtures", "0.1.0", &root, &toolchain, None).expect("discover source fixtures");
    assert_eq!(results.len(), 5, "expected 5 source fixtures");
    for res in &results {
        assert_eq!(
            res.outcome,
            SourceOutcome::Passed,
            "fixture {} failed: {:?}",
            res.test_id.filter_name(),
            res.outcome
        );
    }
}

#[test]
fn p0_x5_and_dg10_filter_and_mismatched_fixture_yield_typed_outcomes() {
    let (_scratch, toolchain) = load_test_toolchain();
    let temp = tempfile::tempdir().expect("tempdir");

    // 1. compile-pass
    let pass_dir = temp.path().join("tests/source/x5/pass-one");
    std::fs::create_dir_all(pass_dir.join("src")).unwrap();
    std::fs::write(pass_dir.join("fixture.toml"), "mode = \"pass\"\n").unwrap();
    std::fs::write(pass_dir.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(pass_dir.join("src/main.telos"), "const a: Int = 1\n").unwrap();

    // 2. compile-fail
    let fail_dir = temp.path().join("tests/source/x5/fail-one");
    std::fs::create_dir_all(fail_dir.join("src")).unwrap();
    std::fs::write(
        fail_dir.join("fixture.toml"),
        "mode = \"fail\"\n[[expect]]\ncode = \"type.binding.initializer_mismatch\"\nat = \"v\"\n",
    )
    .unwrap();
    std::fs::write(fail_dir.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(fail_dir.join("src/main.telos"), "/*@v*/const a: String = 1\n").unwrap();

    // 3. intentionally mismatched
    let mismatch_dir = temp.path().join("tests/source/x5/mismatch-one");
    std::fs::create_dir_all(mismatch_dir.join("src")).unwrap();
    std::fs::write(
        mismatch_dir.join("fixture.toml"),
        "mode = \"fail\"\n[[expect]]\ncode = \"wrong.code.here\"\nat = \"v\"\n",
    )
    .unwrap();
    std::fs::write(mismatch_dir.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(mismatch_dir.join("src/main.telos"), "/*@v*/const a: String = 1\n").unwrap();

    // Filter selects compile-fail fixture cleanly (D-G10).
    let filtered = run_source_fixtures("x5pkg", "0.1.0", temp.path(), &toolchain, Some("fail-one")).expect("discover filtered fixtures");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].outcome, SourceOutcome::Passed);

    // Full run produces 2 Passed + 1 Failed(WrongCode) (P0-X5).
    let all = run_source_fixtures("x5pkg", "0.1.0", temp.path(), &toolchain, None).expect("discover fixtures");
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].outcome, SourceOutcome::Passed);
    assert_eq!(all[2].outcome, SourceOutcome::Passed);
    match &all[1].outcome {
        SourceOutcome::Failed(mismatches) => {
            assert!(
                matches!(mismatches.as_slice(), [Mismatch::WrongCode { expected, .. }] if expected == "wrong.code.here"),
                "unexpected mismatches: {mismatches:?}"
            );
        }
        other => panic!("expected Failed(WrongCode), got {other:?}"),
    }
}

#[test]
fn dg9_source_test_never_parses_stderr() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/source_test");
    for entry in std::fs::read_dir(&dir).expect("read src/source_test") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let text = std::fs::read_to_string(&path).expect("read rs file");
            assert!(
                !text.contains("stderr") && !text.contains("Command::new"),
                "{} must not spawn CLI or parse stderr",
                path.display()
            );
        }
    }
}

#[test]
fn source_fixtures_plan_into_shared_identities_without_compiling() {
    use archon::source_test::plan_source_fixtures;
    use archon::test_identity::TestLane;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/source_fixtures");
    let all = plan_source_fixtures("source_fixtures", "0.1.0", &root, None).expect("plan source fixtures");
    assert_eq!(all.len(), 5);
    assert!(all.iter().all(|id| id.lane == TestLane::Source && id.namespace == "source_fixtures"));
    let narrowed = plan_source_fixtures("source_fixtures", "0.1.0", &root, Some("dogfood/return-mismatch")).expect("plan narrowed source fixtures");
    assert_eq!(narrowed.len(), 1);
    assert_eq!(narrowed[0].filter_name(), "source_fixtures::source::dogfood/return-mismatch");
}

#[test]
fn telosdoc_a1_b2_independent_module_semantic_negative_and_controls() {
    use archon::source_test::verify_module_expectations;
    use telos_core::compiler::attributes::CompileMode;
    use telos_modules::{ModuleComponent, ModulePath};
    use telos_semantic::expectations::ExpectationOutcomeStatus;

    let (_scratch, toolchain) = load_test_toolchain();
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg = temp.path().join("neg_pkg");
    std::fs::create_dir_all(pkg.join("src")).unwrap();
    std::fs::write(
        pkg.join("Archon.toml"),
        "[package]\nname = \"neg_pkg\"\nnamespace = \"neg_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("src/.telos"),
        "expose .valid\nexpose .bad_base\nexpose .wrong_code\nexpose .unexpected_ok\n",
    )
    .unwrap();
    std::fs::write(pkg.join("src/valid.telos"), "/// @expect.type Int\nlet x = 1\n").unwrap();
    std::fs::write(
        pkg.join("src/bad_base.telos"),
        "/// @expect.diagnostic \"class.not_base\"\nclass MyNone is None {}\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("src/wrong_code.telos"),
        "/// @expect.diagnostic \"class.not_found\"\nclass MyNone is None {}\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("src/unexpected_ok.telos"),
        "/// @expect.diagnostic \"class.not_base\"\nclass ValidClass {}\n",
    )
    .unwrap();

    // 1. Positive: real `class MyNone is None {}` expecting `class.not_base` passes with guest_started=false.
    let bad_base = verify_module_expectations(
        &pkg,
        ModulePath::from_components([ModuleComponent::from_identifier("bad_base").unwrap()]),
        &toolchain,
        CompileMode::Debug,
    )
    .expect("verify bad_base");
    assert!(!bad_base.guest_started);
    assert!(bad_base.passed(), "expected class.not_base to pass: {:?}", bad_base.results);

    // 2. Negative control: wrong expected diagnostic code fails.
    let wrong_code = verify_module_expectations(
        &pkg,
        ModulePath::from_components([ModuleComponent::from_identifier("wrong_code").unwrap()]),
        &toolchain,
        CompileMode::Debug,
    )
    .expect("verify wrong_code");
    assert!(!wrong_code.guest_started);
    assert!(!wrong_code.passed());
    assert_eq!(wrong_code.results[0].status, ExpectationOutcomeStatus::Fail);

    // 3. Negative control: unexpected success fails.
    let unexpected_ok = verify_module_expectations(
        &pkg,
        ModulePath::from_components([ModuleComponent::from_identifier("unexpected_ok").unwrap()]),
        &toolchain,
        CompileMode::Debug,
    )
    .expect("verify unexpected_ok");
    assert!(!unexpected_ok.guest_started);
    assert!(!unexpected_ok.passed());
    assert_eq!(unexpected_ok.results[0].status, ExpectationOutcomeStatus::Fail);

    // 4. Independent discovery: verifying `valid` does not eagerly load `bad_base`/`wrong_code`/`unexpected_ok`.
    let valid = verify_module_expectations(
        &pkg,
        ModulePath::from_components([ModuleComponent::from_identifier("valid").unwrap()]),
        &toolchain,
        CompileMode::Release,
    )
    .expect("verify valid");
    assert!(!valid.guest_started);
    assert_eq!(valid.compile_mode, CompileMode::Release);
    assert!(valid.passed(), "expected valid to pass: {:?}", valid.results);
    let discovered_paths: Vec<String> = valid.discovered_modules.iter().map(|m| m.path.to_string()).collect();
    assert!(
        !discovered_paths
            .iter()
            .any(|p| p.contains("bad_base") || p.contains("wrong_code") || p.contains("unexpected_ok")),
        "VerifyIndependentModule must not eagerly discover unrelated exposed siblings: {discovered_paths:?}"
    );
}

#[test]
fn telosdoc_b3_to_e2_parse_static_types_and_runtime_expectations() {
    use archon::source_test::{verify_module_expectations, verify_parse_expectations, verify_runtime_expectations};
    use telos_core::compiler::attributes::CompileMode;
    use telos_modules::{ModuleComponent, ModulePath};

    let (_scratch, toolchain) = load_test_toolchain();
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg = temp.path().join("te_pkg");
    std::fs::create_dir_all(pkg.join("src")).unwrap();
    std::fs::write(
        pkg.join("Archon.toml"),
        "[package]\nname = \"te_pkg\"\nnamespace = \"te_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("src/.telos"),
        "expose .parse_neg\nexpose .broken_header\nexpose .types_static\nexpose .runtime_ok\n",
    )
    .unwrap();
    std::fs::write(pkg.join("src/parse_neg.telos"), "@!test\n/// @expect.diagnostic \"syntax.\"\nlet x = (\n").unwrap();
    std::fs::write(pkg.join("src/broken_header.telos"), "@!unknown_header(\nlet x = 1\n").unwrap();
    std::fs::write(
        pkg.join("src/types_static.telos"),
        "/// @expect.type Int\nlet a = 1\n/// @expect.value.static 42\nconst c = 40 + 2\n",
    )
    .unwrap();

    let pkg_rt = temp.path().join("te_rt_pkg");
    std::fs::create_dir_all(pkg_rt.join("src")).unwrap();
    std::fs::write(
        pkg_rt.join("Archon.toml"),
        "[package]\nname = \"te_rt_pkg\"\nnamespace = \"te_rt_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n",
    )
    .unwrap();
    std::fs::write(pkg_rt.join("src/.telos"), "expose .runtime_ok\n").unwrap();
    std::fs::write(
        pkg_rt.join("src/runtime_ok.telos"),
        "/// @expect.value 42\nlet v = 40 + 2\n/// @expect.stdout \"hello telosdoc\"\nprint(\"hello telosdoc\")\n",
    )
    .unwrap();

    // B3: valid header + broken body matches syntax.* without starting VM.
    let parse_neg = verify_parse_expectations(&pkg.join("src/parse_neg.telos")).expect("parse_neg");
    assert!(!parse_neg.guest_started);
    assert!(parse_neg.passed, "expected parse_neg to pass: {parse_neg:?}");

    // B3 negative control: broken header cannot pass as parse-negative.
    assert!(verify_parse_expectations(&pkg.join("src/broken_header.telos")).is_err());

    // B4 + C1 + C2: Release mode & checked type + static constant expectation.
    let types_static = verify_module_expectations(
        &pkg,
        ModulePath::from_components([ModuleComponent::from_identifier("types_static").unwrap()]),
        &toolchain,
        CompileMode::Release,
    )
    .expect("types_static");
    assert!(!types_static.guest_started);
    assert_eq!(types_static.compile_mode, CompileMode::Release);
    assert!(types_static.passed(), "expected C1/C2 to pass: {:?}", types_static.results);

    // D1-E2: Runtime execution with ExpectationObserver and whole-case stdout capture.
    let runtime_ok = verify_runtime_expectations(&pkg_rt.join("src/runtime_ok.telos"), &toolchain).expect("runtime_ok");
    assert!(runtime_ok.guest_started);
    assert!(runtime_ok.passed, "expected runtime_ok to pass: {runtime_ok:?}");
}

#[test]
fn telosdoc_runtime_class_type_error_and_negative_controls() {
    use archon::source_test::{verify_module_expectations, verify_runtime_expectations};
    use telos_core::compiler::attributes::CompileMode;
    use telos_modules::{ModuleComponent, ModulePath};

    let (_scratch, toolchain) = load_test_toolchain();
    let temp = tempfile::tempdir().expect("tempdir");
    let make_pkg = |name: &str, body: &str| {
        let pkg = temp.path().join(name);
        std::fs::create_dir_all(pkg.join("src")).unwrap();
        std::fs::write(
            pkg.join("Archon.toml"),
            format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n\n[lib]\n"),
        )
        .unwrap();
        std::fs::write(pkg.join("src/.telos"), "expose .case\n").unwrap();
        let case_path = pkg.join("src/case.telos");
        std::fs::write(&case_path, body).unwrap();
        (pkg, case_path)
    };

    let (pkg_static_ok, _) = make_pkg("static_ok", "/// @expect.type Int\nlet a = 1\n");
    let (_, class_ok_path) = make_pkg("class_ok", "/// @expect.class Int\nlet a = 1\n");
    let (_, class_bad_path) = make_pkg("class_bad", "/// @expect.class String\nlet a = 1\n");
    let (_, type_rt_ok_path) = make_pkg("type_rt_ok", "/// @expect.type.runtime (Int, String)\nlet pair = (1, \"ok\")\n");
    let (_, error_ok_path) = make_pkg("error_ok", "/// @expect.error \"boom\"\nthrow Error(\"boom\")\n");
    let (_, error_missing_path) = make_pkg("error_missing", "/// @expect.error \"boom\"\nlet ok = 1\n");
    let (_, stdout_bad_path) = make_pkg("stdout_bad", "/// @expect.stdout \"expected\"\nprint(\"actual\")\n");

    let class_ok = verify_runtime_expectations(&class_ok_path, &toolchain).expect("class_ok");
    assert!(class_ok.guest_started && class_ok.passed, "class_ok failed: {class_ok:?}");

    let class_bad = verify_runtime_expectations(&class_bad_path, &toolchain).expect("class_bad");
    assert!(class_bad.guest_started && !class_bad.passed, "class_bad must fail");

    let type_rt_ok = verify_runtime_expectations(&type_rt_ok_path, &toolchain).expect("type_rt_ok");
    assert!(type_rt_ok.guest_started && type_rt_ok.passed, "type_rt_ok failed: {type_rt_ok:?}");

    let error_ok = verify_runtime_expectations(&error_ok_path, &toolchain).expect("error_ok");
    assert!(error_ok.guest_started && error_ok.passed, "error_ok failed: {error_ok:?}");

    let error_missing = verify_runtime_expectations(&error_missing_path, &toolchain).expect("error_missing");
    assert!(error_missing.guest_started && !error_missing.passed, "error_missing must fail");

    let stdout_bad = verify_runtime_expectations(&stdout_bad_path, &toolchain).expect("stdout_bad");
    assert!(stdout_bad.guest_started && !stdout_bad.passed, "stdout_bad must fail");

    // B4: Debug vs Release mode both propagate cleanly on independent module verification.
    let debug_res = verify_module_expectations(
        &pkg_static_ok,
        ModulePath::from_components([ModuleComponent::from_identifier("case").unwrap()]),
        &toolchain,
        CompileMode::Debug,
    )
    .expect("debug_res");
    assert_eq!(debug_res.compile_mode, CompileMode::Debug);
    assert!(debug_res.passed());
}
