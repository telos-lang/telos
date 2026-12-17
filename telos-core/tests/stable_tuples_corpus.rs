//! Dual-mode TelosDoc Expectations corpus runner for Stable Tuples.
//!
//! Discovers all migrated Stable Tuples `.telos` fixtures under
//! `docs/workflow/plans/stable-tuples/fixtures/` (21 root positives,
//! 14 `negative/`, 2 `runtime-failures/`, 1 `optimization/` — excluding
//! `artifact-roundtrip/`, which is qualified by cross-package `.telosc` tests)
//! and executes them in both `ProductOptimizationMode::Disabled` and
//! `ProductOptimizationMode::Enabled` modes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use telos_common::range::SourceRange;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::compiler::lib::ProductOptimizationMode;
use telos_core::modules::canonical_artifact::{load_universe_telosc, LoadedUniverseArtifact};
use telos_core::modules::compile::{
    EntrySelection, ProgramCompilationOptions, ProgramCompileError,
};
use telos_core::vm::expectation_observer::{
    ExpectationObserver, RegisteredObservationSite, RuntimeExpectationOracle,
};
use telos_semantic::expectations::{
    attach_module_expectations, evaluate_semantic_expectations, parse_expect_value_pattern,
    AttachedExpectation, ExpectValuePattern, ExpectationOutcomeStatus, ExpectationResult,
    ExpectationTargetKind,
};

mod stable_tuple_oracle {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../telos-semantic/tests/support/stable_tuple_oracle.rs"
    ));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FixtureCategory {
    Positive,
    Optimization,
    Negative,
    RuntimeFailure,
}

#[derive(Debug, Clone)]
struct CorpusFixture {
    rel_path: String,
    abs_path: PathBuf,
    category: FixtureCategory,
}

fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/workflow/plans/stable-tuples/fixtures")
}

fn discover_corpus_fixtures() -> Vec<CorpusFixture> {
    let root = fixtures_root();
    let mut out = Vec::new();
    collect_telos_files(&root, &root, &mut out);
    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    out
}

fn collect_telos_files(root: &Path, dir: &Path, out: &mut Vec<CorpusFixture>) {
    let entries = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read fixture directory {}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("artifact-roundtrip") {
                continue;
            }
            collect_telos_files(root, &path, out);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("telos") {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .expect("fixture under root")
            .to_string_lossy()
            .replace('\\', "/");
        let category = if rel.starts_with("negative/") {
            FixtureCategory::Negative
        } else if rel.starts_with("runtime-failures/") {
            FixtureCategory::RuntimeFailure
        } else if rel.starts_with("optimization/") {
            FixtureCategory::Optimization
        } else {
            FixtureCategory::Positive
        };
        out.push(CorpusFixture {
            rel_path: rel,
            abs_path: path,
            category,
        });
    }
}

fn assert_semantic_results_pass(rel_path: &str, context: &str, results: &[ExpectationResult]) {
    let failures: Vec<&ExpectationResult> = results
        .iter()
        .filter(|r| {
            matches!(
                r.status,
                ExpectationOutcomeStatus::Fail | ExpectationOutcomeStatus::Blocked
            )
        })
        .collect();
    assert!(
        failures.is_empty(),
        "[{rel_path}] ({context}) semantic expectations failed: {failures:#?}"
    );
}

fn target_range(target: &ExpectationTargetKind) -> Option<SourceRange> {
    match target {
        ExpectationTargetKind::Initializer { range, .. }
        | ExpectationTargetKind::Expression { range, .. } => Some(*range),
        ExpectationTargetKind::Module | ExpectationTargetKind::Declaration { .. } => None,
    }
}

fn build_observation_sites(
    rel_path: &str,
    attached: &[AttachedExpectation],
    snapshot: &telos_semantic::SemanticSnapshot,
) -> ExpectationObserver {
    let mut by_range: BTreeMap<SourceRange, Vec<RuntimeExpectationOracle>> = BTreeMap::new();
    for exp in attached {
        let Some(range) = target_range(&exp.target) else {
            continue;
        };
        match exp.namespace.as_str() {
            "value" => {
                let pattern: ExpectValuePattern = parse_expect_value_pattern(&exp.payload)
                    .unwrap_or_else(|err| {
                        panic!(
                            "[{rel_path}] invalid @expect value pattern `{}`: {err}",
                            exp.payload
                        )
                    });
                by_range
                    .entry(range)
                    .or_default()
                    .push(RuntimeExpectationOracle::Value {
                        pattern,
                        tolerance: None,
                    });
            }
            "class" => {
                by_range
                    .entry(range)
                    .or_default()
                    .push(RuntimeExpectationOracle::Class {
                        expected_name: exp.payload.trim().into(),
                    });
            }
            "type.runtime" => {
                let callable = match &exp.target {
                    ExpectationTargetKind::Initializer { callable, .. }
                    | ExpectationTargetKind::Expression { callable, .. } => callable,
                    _ => unreachable!("runtime type target must be an expression"),
                };
                let (store, ty) = telos_semantic::expectations::resolve_expected_type_in_isolated_store(
                    snapshot, &exp.module, callable, &exp.payload,
                ).unwrap_or_else(|err| panic!("[{rel_path}] runtime type oracle: {err}"));
                let bundle = telos_semantic::metadata::MetadataExporter::new(
                    &store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimeMinimal,
                )
                    .with_project_universe(&snapshot.module_products.universe)
                    .build_bundle(&[(&exp.module, "expectation", ty)])
                    .unwrap_or_else(|err| panic!("[{rel_path}] runtime type export: {err}"));
                telos_type_meta::validate::validate_metadata_bundle(
                    &bundle, &telos_type_meta::validate::ValidationLimits::default(),
                ).unwrap_or_else(|err| panic!("[{rel_path}] invalid runtime type metadata: {err}"));
                let form = bundle.runtime_roots.first().expect("expectation root").form;
                by_range.entry(range).or_default().push(RuntimeExpectationOracle::IsolatedTypeRuntime {
                    bundle: Arc::new(bundle), form,
                });
            }
            _ => {}
        }
    }

    let mut observer = ExpectationObserver::new();
    for (idx, (range, oracles)) in by_range.into_iter().enumerate() {
        observer.register_site(RegisteredObservationSite {
            site_id: u32::try_from(idx).expect("site_id fits u32"),
            range,
            oracles,
        });
    }
    observer
}

fn run_positive_fixture(
    universe: &LoadedUniverseArtifact,
    fixture: &CorpusFixture,
    mode: ProductOptimizationMode,
) {
    let mut options = ProgramCompilationOptions::default();
    options.observe_expectations = true;
    let program = universe
        .compile_user_entry_with_options(EntrySelection::Module(fixture.abs_path.clone()), &options)
        .unwrap_or_else(|err| {
            panic!(
                "[{}] ({mode:?}) compilation with expectation options failed: {err:?}",
                fixture.rel_path
            )
        });

    let snapshot = program
        .semantic_snapshot
        .as_ref()
        .expect("compiled program retains semantic snapshot");

    let attached = attach_module_expectations(snapshot, &program.entry).unwrap_or_else(|err| {
        panic!(
            "[{}] ({mode:?}) failed to attach expectations: {err:?}",
            fixture.rel_path
        )
    });

    let sem_results = evaluate_semantic_expectations(snapshot, &attached);
    assert_semantic_results_pass(&fixture.rel_path, &format!("{mode:?}"), &sem_results);

    let observer = build_observation_sites(&fixture.rel_path, &attached, snapshot);
    let mut vm = universe.new_vm().expect("create VM from Universe artifact");
    vm.product_optimization_mode = mode;
    vm.expectation_observer = Some(observer);
    if let Err(err) = vm.run_compiled(&program) {
        panic!(
            "[{}] ({mode:?}) VM execution failed: {err:?}",
            fixture.rel_path
        );
    }

    let observer = vm
        .expectation_observer
        .take()
        .expect("expectation observer preserved after run_compiled");
    if let Err(errors) = observer.verify_all_non_vacuous() {
        panic!(
            "[{}] ({mode:?}) runtime expectations failed: {errors:#?}",
            fixture.rel_path
        );
    }
}

fn run_negative_fixture(universe: &LoadedUniverseArtifact, fixture: &CorpusFixture) {
    let source: Arc<str> = fs::read_to_string(&fixture.abs_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", fixture.rel_path))
        .into();

    let result = universe.compile_user_entry_with_options(
        EntrySelection::Module(fixture.abs_path.clone()),
        &ProgramCompilationOptions::default(),
    );
    match result {
        Ok(program) => {
            let snapshot = program
                .semantic_snapshot
                .as_ref()
                .expect("compiled program retains semantic snapshot");
            let attached = attach_module_expectations(snapshot, &program.entry)
                .unwrap_or_else(|err| {
                    panic!(
                        "[{}] failed to attach expectations: {err:?}",
                        fixture.rel_path
                    )
                });
            let results = evaluate_semantic_expectations(snapshot, &attached);
            assert_semantic_results_pass(&fixture.rel_path, "negative-ok", &results);
            assert!(
                results
                    .iter()
                    .any(|r| r.status == ExpectationOutcomeStatus::Pass),
                "[{}] negative fixture unexpectedly passed analysis without any passing @expect.diagnostic: {results:#?}",
                fixture.rel_path
            );
        }
        Err(ProgramCompileError::Parse(parse_err)) => {
            assert!(
                source.contains("@expect.diagnostic(phase: parse)"),
                "[{}] unexpected parse error when semantic rejection was expected: {parse_err:?}",
                fixture.rel_path
            );
        }
        Err(ProgramCompileError::Semantic(sem_err)) => {
            let snapshot = sem_err.snapshot.as_ref().unwrap_or_else(|| {
                panic!(
                    "[{}] semantic error did not carry a SemanticSnapshot for @expect.diagnostic verification",
                    fixture.rel_path
                )
            });
            let Some((entry_id, _)) = snapshot.sources.iter().next() else {
                panic!(
                    "[{}] semantic snapshot had no source modules",
                    fixture.rel_path
                );
            };
            let attached =
                attach_module_expectations(snapshot, entry_id).unwrap_or_else(|err| {
                    panic!(
                        "[{}] failed to attach expectations on semantic error snapshot: {err:?}",
                        fixture.rel_path
                    )
                });
            let results = evaluate_semantic_expectations(snapshot, &attached);
            assert_semantic_results_pass(&fixture.rel_path, "negative-semantic", &results);
            assert!(
                results
                    .iter()
                    .any(|r| r.status == ExpectationOutcomeStatus::Pass),
                "[{}] semantic diagnostic expectation did not match any diagnostic: {results:#?}",
                fixture.rel_path
            );
        }
        Err(other) => {
            panic!(
                "[{}] unexpected compile failure kind (expected parse or semantic diagnostic): {other:?}",
                fixture.rel_path
            );
        }
    }
}

fn extract_expected_error_kind(source: &str) -> Option<&str> {
    let marker = "@expect.error(kind: \"";
    let start = source.find(marker)? + marker.len();
    let end = source[start..].find('"')?;
    Some(&source[start..start + end])
}

fn run_runtime_failure_fixture(
    universe: &LoadedUniverseArtifact,
    fixture: &CorpusFixture,
    mode: ProductOptimizationMode,
) {
    let source: Arc<str> = fs::read_to_string(&fixture.abs_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", fixture.rel_path))
        .into();

    let mut options = ProgramCompilationOptions::default();
    options.observe_expectations = true;
    let program = universe
        .compile_user_entry_with_options(EntrySelection::Module(fixture.abs_path.clone()), &options)
        .unwrap_or_else(|err| {
            panic!(
                "[{}] ({mode:?}) runtime-failure fixture must compile cleanly, got compile error: {err:?}",
                fixture.rel_path
            )
        });
    let snapshot = program
        .semantic_snapshot
        .as_ref()
        .expect("compiled program retains semantic snapshot");
    let attached = attach_module_expectations(snapshot, &program.entry).unwrap_or_else(|err| {
        panic!(
            "[{}] ({mode:?}) failed to attach expectations: {err:?}",
            fixture.rel_path
        )
    });
    let sem_results = evaluate_semantic_expectations(snapshot, &attached);
    assert_semantic_results_pass(&fixture.rel_path, &format!("{mode:?}"), &sem_results);

    let mut vm = universe.new_vm().expect("create VM from Universe artifact");
    vm.product_optimization_mode = mode;
    vm.expectation_observer = Some(ExpectationObserver::new());
    match vm.run_compiled(&program) {
        Ok(()) => panic!(
            "[{}] ({mode:?}) expected runtime failure, but execution succeeded",
            fixture.rel_path
        ),
        Err(err) => {
            if let Some(expected_kind) = extract_expected_error_kind(&source) {
                let err_debug = format!("{err:?}");
                assert!(
                    err_debug.contains(expected_kind),
                    "[{}] ({mode:?}) runtime error `{err_debug}` did not match @expect.error(kind: \"{expected_kind}\")",
                    fixture.rel_path
                );
            }
        }
    }
}

#[test]
fn stable_tuple_mixed_expansion_preserves_checked_source_in_both_modes() {
    let universe_path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc"));
    let universe = load_universe_telosc(&universe_path, &ValidationLimits::default())
        .expect("load artifacts/universe.telosc");
    let fixture = CorpusFixture {
        rel_path: "mixed-expansion.telos".into(),
        abs_path: fixtures_root().join("../qualification/continuation-2026-12-15-mixed-expansion-provenance/mixed-expansion.telos"),
        category: FixtureCategory::Positive,
    };
    for mode in [ProductOptimizationMode::Disabled, ProductOptimizationMode::Enabled] {
        run_positive_fixture(&universe, &fixture, mode);
    }
}

#[test]
fn stable_tuples_corpus_inventory_matches_canonical_38_migrated_fixtures() {
    let fixtures = discover_corpus_fixtures();
    let positives = fixtures
        .iter()
        .filter(|f| f.category == FixtureCategory::Positive)
        .count();
    let negatives = fixtures
        .iter()
        .filter(|f| f.category == FixtureCategory::Negative)
        .count();
    let runtime_failures = fixtures
        .iter()
        .filter(|f| f.category == FixtureCategory::RuntimeFailure)
        .count();
    let optimizations = fixtures
        .iter()
        .filter(|f| f.category == FixtureCategory::Optimization)
        .count();

    assert_eq!(positives, 21, "expected 21 root positive fixtures");
    assert_eq!(negatives, 14, "expected 14 negative fixtures");
    assert_eq!(runtime_failures, 2, "expected 2 runtime-failure fixtures");
    assert_eq!(optimizations, 1, "expected 1 optimization input fixture");
    assert_eq!(
        fixtures.len(),
        38,
        "expected 38 fixtures outside artifact-roundtrip/"
    );
}

#[test]
fn stable_tuples_corpus_passes_in_both_product_optimization_modes() {
    let universe_path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc"));
    let universe = load_universe_telosc(&universe_path, &ValidationLimits::default())
        .expect("load artifacts/universe.telosc");
    let fixtures = discover_corpus_fixtures();
    let mut failures = Vec::new();
    let mut passed = 0;
    for fixture in &fixtures {
        let modes = match fixture.category {
            FixtureCategory::Negative => &[ProductOptimizationMode::Disabled][..],
            _ => &[ProductOptimizationMode::Disabled, ProductOptimizationMode::Enabled][..],
        };
        for &mode in modes {
            let name = format!("{} ({mode:?})", fixture.rel_path);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                match fixture.category {
                    FixtureCategory::Positive | FixtureCategory::Optimization => {
                        run_positive_fixture(&universe, fixture, mode);
                    }
                    FixtureCategory::Negative => run_negative_fixture(&universe, fixture),
                    FixtureCategory::RuntimeFailure => run_runtime_failure_fixture(&universe, fixture, mode),
                }
            }));
            match result {
                Ok(()) => {
                    passed += 1;
                    eprintln!("CORPUS PASS {name}");
                }
                Err(payload) => {
                    let detail = payload.downcast_ref::<String>().map(String::as_str)
                        .or_else(|| payload.downcast_ref::<&str>().copied())
                        .unwrap_or("non-string panic");
                    failures.push(format!("{name}: {detail}"));
                    eprintln!("CORPUS FAIL {name}");
                }
            }
        }
    }
    eprintln!("CORPUS SUMMARY: {passed} passed, {} failed", failures.len());
    assert!(failures.is_empty(), "corpus failures:\n{}", failures.join("\n"));

}

#[test]
fn stable_tuples_g1_and_g3_differential_oracles_are_present() {
    let g1 = stable_tuple_oracle::load();
    assert!(!g1.shapes.is_empty(), "G1 oracle shapes must be populated");
    assert!(
        !g1.relations.is_empty(),
        "G1 oracle relations must be populated"
    );
    assert!(
        !g1.memberships.is_empty(),
        "G1 oracle memberships must be populated"
    );

    let g3_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../telos-semantic/tests/fixtures/stable_tuple_g3");
    for name in [
        "integer-lookup.json",
        "symbol-lookup.json",
        "generic-substitution.json",
        "slicing.json",
        "generated-symbols.json",
        "generated-slices.json",
    ] {
        let path = g3_dir.join(name);
        let bytes = fs::read(&path)
            .unwrap_or_else(|e| panic!("missing G3 fixture {}: {e}", path.display()));
        assert!(
            !bytes.is_empty(),
            "G3 fixture {} must be non-empty",
            path.display()
        );
    }
}
