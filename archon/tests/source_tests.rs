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
