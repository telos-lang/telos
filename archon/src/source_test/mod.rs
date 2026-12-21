pub mod extract;
pub mod fixture;
pub mod marker;
pub mod matcher;
pub mod materialize;
pub mod outcome;

use crate::test_identity::TestIdentity;
use crate::toolchain::Toolchain;
use fixture::{DiscoveredFixture, SourceDiscoveryError, discover_fixtures};
use matcher::{Mismatch, match_fixture};
use materialize::materialize_fixture;
use outcome::{SourceFixtureResult, SourceOutcome};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct SourceLaneReport {
    pub passed: usize,
    pub failed: usize,
    pub records: Vec<crate::harness::CaseRecord>,
    pub matched_ids: BTreeSet<String>,
}

/// Runs all discovered source fixtures for a package that match `filter`,
/// returning typed `SourceFixtureResult`s from the compiler's structured diagnostics.
pub fn run_source_fixtures(
    package_name: &str,
    package_version: &str,
    package_root: &Path,
    toolchain: &Toolchain,
    filter: Option<&str>,
) -> Result<Vec<SourceFixtureResult>, SourceDiscoveryError> {
    let discovered = discover_fixtures(package_name, package_version, package_root)?;
    Ok(run_discovered_fixtures(&discovered, toolchain, filter))
}

/// Plans the source lane: identities of the fixtures `filter` selects, in run order,
/// without compiling or running anything.
pub fn plan_source_fixtures(
    package_name: &str,
    package_version: &str,
    package_root: &Path,
    filter: Option<&str>,
) -> Result<Vec<TestIdentity>, SourceDiscoveryError> {
    Ok(discover_fixtures(package_name, package_version, package_root)?
        .iter()
        .map(|fix| fix.test_id.identity())
        .filter(|identity| identity.selected_by(filter))
        .collect())
}

/// Static source-fixture catalog used by archon test --catalog.
pub fn catalog_source_fixtures(
    package_name: &str,
    package_version: &str,
    package_root: &Path,
    filter: Option<&str>,
) -> Result<Vec<fixture::SourceTestId>, SourceDiscoveryError> {
    Ok(discover_fixtures(package_name, package_version, package_root)?
        .into_iter()
        .map(|fixture| fixture.test_id)
        .filter(|id| id.identity().selected_by(filter))
        .collect())
}

/// Executes a pre-discovered list of source fixtures.
pub fn run_discovered_fixtures(discovered: &[DiscoveredFixture], toolchain: &Toolchain, filter: Option<&str>) -> Vec<SourceFixtureResult> {
    let mut results = Vec::new();
    for fix in discovered {
        if !fix.test_id.identity().selected_by(filter) {
            continue;
        }
        let outcome = match &fix.validated {
            Err(reason) => SourceOutcome::Failed(vec![Mismatch::FixtureInvalid(reason.clone())]),
            Ok(validated) => {
                let slug = format!("fixture_{}", fix.test_id.path.join("_").replace('-', "_"));
                match materialize_fixture(&slug, validated) {
                    Err(reason) => SourceOutcome::Failed(vec![Mismatch::ToolFailure(reason)]),
                    Ok(mat) => {
                        let actual = extract::check_materialized(toolchain, &mat, validated);
                        let mismatches = match_fixture(validated, &actual);
                        if mismatches.is_empty() {
                            SourceOutcome::Passed
                        } else {
                            SourceOutcome::Failed(mismatches)
                        }
                    }
                }
            }
        };
        results.push(SourceFixtureResult {
            test_id: fix.test_id.clone(),
            outcome,
        });
    }
    results
}

#[derive(Clone, Debug)]
pub struct PlannedSourceSuite {
    pub package_name: String,
    pub total: usize,
    pub selected: Vec<DiscoveredFixture>,
    pub matched_ids: BTreeSet<String>,
}

/// Discovers source fixtures in canonical path order without filtering or executing.
pub fn discover_source_tests(package_name: &str, package_version: &str, package_root: &Path) -> Result<Vec<DiscoveredFixture>, SourceDiscoveryError> {
    discover_fixtures(package_name, package_version, package_root)
}

/// Applies the shared global selector/history/shard pipeline to discovered
/// source fixtures before any test begins executing.
pub fn plan_source_tests(
    package_name: &str,
    discovered: &[DiscoveredFixture],
    filter: Option<&str>,
    ids: &[String],
    only_failed_ids: Option<&BTreeSet<String>>,
    shard: Option<crate::test_plan::TestShardSpec>,
    shard_cursor: &mut usize,
) -> PlannedSourceSuite {
    let mut selected = Vec::new();
    let mut matched_ids = BTreeSet::new();
    for fixture in discovered {
        let id = fixture.test_id.stable_id.to_hex();
        if ids.iter().any(|requested| requested.eq_ignore_ascii_case(&id)) {
            matched_ids.insert(id.clone());
        }
        let filter_selected = fixture.test_id.identity().selected_by(filter);
        if crate::test_plan::common_case_selected(&id, ids, only_failed_ids, filter_selected, true, shard, shard_cursor) {
            selected.push(fixture.clone());
        }
    }
    PlannedSourceSuite {
        package_name: package_name.to_string(),
        total: discovered.len(),
        selected,
        matched_ids,
    }
}

/// Executes a pre-frozen source test plan with zero further selection or sharding.
pub fn execute_source_plan(plan: &PlannedSourceSuite, toolchain: &Toolchain) -> SourceLaneReport {
    if plan.total == 0 {
        return SourceLaneReport::default();
    }
    let results = run_discovered_fixtures(&plan.selected, toolchain, None);
    let filtered_out = plan.total.saturating_sub(results.len());
    println!("running source fixtures for `{}`", plan.package_name);

    let mut report = SourceLaneReport {
        matched_ids: plan.matched_ids.clone(),
        ..SourceLaneReport::default()
    };
    for res in &results {
        let record = res.to_case_record();
        match &record.status {
            crate::harness::CaseStatus::Pass => {
                report.passed += 1;
            }
            crate::harness::CaseStatus::Fail(msg) => {
                report.failed += 1;
                println!("  FAIL {}::{}::{}: {msg}", plan.package_name, record.suite, record.case);
            }
            crate::harness::CaseStatus::Skip(_) => {}
            crate::harness::CaseStatus::TimedOut(_) | crate::harness::CaseStatus::Crashed(_) | crate::harness::CaseStatus::Cancelled(_) => {
                report.failed += 1;
            }
        }
        report.records.push(record);
    }
    println!(
        "  source: {} passed, {} failed, 0 skipped, {filtered_out} filtered out",
        report.passed, report.failed
    );
    report
}

/// Runs the source lane under the same history/filter/shard ordering used by
/// runtime V2 planning. Source fixtures currently have no tag/runtime-kind
/// policy, but they do carry the same opaque StableTestId domain.
#[allow(clippy::too_many_arguments)]
pub fn run_source_lane(
    package_name: &str,
    package_version: &str,
    package_root: &Path,
    toolchain: &Toolchain,
    filter: Option<&str>,
    ids: &[String],
    only_failed_ids: Option<&BTreeSet<String>>,
    shard: Option<crate::test_plan::TestShardSpec>,
    shard_cursor: &mut usize,
    no_run: bool,
) -> Result<SourceLaneReport, SourceDiscoveryError> {
    let discovered = discover_source_tests(package_name, package_version, package_root)?;
    if discovered.is_empty() || no_run {
        return Ok(SourceLaneReport::default());
    }
    let plan = plan_source_tests(package_name, &discovered, filter, ids, only_failed_ids, shard, shard_cursor);
    Ok(execute_source_plan(&plan, toolchain))
}

#[derive(Clone, Debug)]
pub struct ModuleExpectationOutcome {
    pub results: Vec<telos_semantic::expectations::ExpectationResult>,
    pub guest_started: bool,
    pub discovered_modules: BTreeSet<telos_modules::ModuleId>,
    pub compile_mode: telos_core::compiler::attributes::CompileMode,
}

impl ModuleExpectationOutcome {
    pub fn passed(&self) -> bool {
        !self.results.is_empty()
            && self
                .results
                .iter()
                .all(|res| res.status == telos_semantic::expectations::ExpectationOutcomeStatus::Pass)
    }
}

/// Verifies a single independent module's `@expect.*` semantic expectations
/// using `telos_semantic::expectations` directly (no second matcher) without
/// starting a VM or eagerly checking unrelated exposed sibling negatives.
pub fn verify_module_expectations(
    project_root: &Path,
    entry_path: telos_modules::ModulePath,
    toolchain: &Toolchain,
    compile_mode: telos_core::compiler::attributes::CompileMode,
) -> Result<ModuleExpectationOutcome, String> {
    let verified = telos_core::modules::verify_package_module_semantics(project_root, entry_path, toolchain.universe.as_ref(), compile_mode)
        .map_err(|error| error.to_string())?;
    let attached = telos_semantic::expectations::attach_module_expectations(&verified.snapshot, &verified.entry)
        .map_err(|error| error.message.to_string())?;
    let results = telos_semantic::expectations::evaluate_semantic_expectations(&verified.snapshot, &attached);
    Ok(ModuleExpectationOutcome {
        results,
        guest_started: verified.guest_started,
        discovered_modules: verified.discovered_modules,
        compile_mode: verified.compile_mode,
    })
}

/// Outcome of verifying a parse-negative module's `@expect.diagnostic` directives
/// without entering semantic checking or starting a VM (`B3`).
#[derive(Clone, Debug)]
pub struct ParseExpectationOutcome {
    pub passed: bool,
    pub matched_codes: Vec<String>,
    pub observed_codes: Vec<String>,
    pub guest_started: bool,
}

/// Verifies a parse-negative module (`@!test`, valid header, broken body)
/// against its `@expect.diagnostic` directives without starting a VM.
pub fn verify_parse_expectations(source_path: &Path) -> Result<ParseExpectationOutcome, String> {
    let text = std::fs::read_to_string(source_path).map_err(|error| error.to_string())?;
    let parse = telos_ast::parser::parse(&text, 0);
    if parse.program.preamble.metadata.is_empty() {
        return Err(format!("missing valid @!test module header in {}", source_path.display()));
    }
    let header_end = parse.program.preamble.range.end;
    if parse.errors.iter().any(|e| e.range.start < header_end) {
        return Err(format!("malformed module header in {}: {:?}", source_path.display(), parse.errors));
    }
    let observed_codes: Vec<String> = parse.errors.iter().map(|e| e.kind.code().to_string()).collect();
    let trivia = telos_ast::lexer::scan_comment_trivia(&text).map_err(|err| format!("{err:?}"))?;
    let mut expected_codes = Vec::new();
    for block in telos_doc::normalize::form_doc_blocks(&text, &trivia) {
        let parsed_doc = telos_doc::parser::parse_documentation(&block);
        for directive in parsed_doc.document.directives {
            if let telos_doc::directive::DocDirectiveSyntax::Expect {
                namespace: telos_doc::directive::ExpectationNamespace::Diagnostic,
                payload,
                ..
            } = directive
            {
                let trimmed = payload.trim().trim_matches('"').to_string();
                if !trimmed.is_empty() {
                    expected_codes.push(trimmed);
                }
            }
        }
    }
    if expected_codes.is_empty() {
        return Err(format!("no @expect.diagnostic directive found in {}", source_path.display()));
    }
    let mut matched_codes = Vec::new();
    let mut all_matched = true;
    for expected in &expected_codes {
        if observed_codes.iter().any(|code| code == expected || code.starts_with(expected)) {
            matched_codes.push(expected.clone());
        } else {
            all_matched = false;
        }
    }
    Ok(ParseExpectationOutcome {
        passed: all_matched && !observed_codes.is_empty(),
        matched_codes,
        observed_codes,
        guest_started: false,
    })
}

/// Outcome of compiling and executing a module with runtime `@expect.*`
/// observation sites (`D1`–`E2`).
#[derive(Clone, Debug)]
pub struct RuntimeExpectationOutcome {
    pub passed: bool,
    pub guest_started: bool,
    pub stdout: String,
    pub guest_error: Option<String>,
    pub observer_errors: Vec<String>,
}

/// Compiles and executes an independent `.telos` module with `ExpectationObserver`
/// attached, verifying `@expect.value` and capturing guest stdout/errors (`D1`–`E2`).
pub fn verify_runtime_expectations(
    source_path: &Path,
    toolchain: &Toolchain,
) -> Result<RuntimeExpectationOutcome, String> {
    use telos_core::modules::compile::{EntrySelection, ProgramCompilationOptions};
    use telos_core::vm::expectation_observer::{ExpectationObserver, RegisteredObservationSite, RuntimeExpectationOracle};
    use telos_semantic::expectations::{
        attach_module_expectations, evaluate_semantic_expectations, parse_expect_value_pattern,
        ExpectationOutcomeStatus, ExpectationTargetKind,
    };

    let mut options = ProgramCompilationOptions::default();
    options.observe_expectations = true;
    let program = toolchain
        .universe
        .compile_user_entry_with_options(EntrySelection::Module(source_path.to_path_buf()), &options)
        .map_err(|err| format!("compile failed: {err:?}"))?;

    let snapshot = program
        .semantic_snapshot
        .as_ref()
        .ok_or_else(|| "compiled program has no semantic snapshot".to_string())?;
    let attached = attach_module_expectations(snapshot, &program.entry).map_err(|err| err.message.to_string())?;
    let sem_results = evaluate_semantic_expectations(snapshot, &attached);
    let sem_ok = sem_results
        .iter()
        .all(|r| r.status != ExpectationOutcomeStatus::Fail);
    if !sem_ok {
        return Ok(RuntimeExpectationOutcome {
            passed: false,
            guest_started: false,
            stdout: String::new(),
            guest_error: Some(format!("semantic expectations failed: {sem_results:?}")),
            observer_errors: Vec::new(),
        });
    }

    let mut by_range: std::collections::BTreeMap<telos_common::range::SourceRange, Vec<RuntimeExpectationOracle>> = std::collections::BTreeMap::new();
    let mut expected_stdout: Option<String> = None;
    let mut expected_err_stream: Option<String> = None;
    let mut expected_error: Option<String> = None;
    for exp in &attached {
        let target_range = || match &exp.target {
            ExpectationTargetKind::Initializer { range, .. }
            | ExpectationTargetKind::Expression { range, .. } => telos_common::range::SourceRange::new(range.start, range.end),
            ExpectationTargetKind::Module | ExpectationTargetKind::Declaration { .. } => {
                telos_common::range::SourceRange::new(exp.directive_range.start, exp.directive_range.end)
            }
        };
        match &exp.namespace {
            telos_doc::directive::ExpectationNamespace::Value => {
                let pattern = parse_expect_value_pattern(&exp.payload)?;
                let tolerance = telos_semantic::expectations::parse_expect_tolerance(&exp.options)?;
                by_range.entry(target_range()).or_default().push(RuntimeExpectationOracle::Value { pattern, tolerance });
            }
            telos_doc::directive::ExpectationNamespace::Class => {
                by_range.entry(target_range()).or_default().push(RuntimeExpectationOracle::Class {
                    expected_name: exp.payload.trim().trim_matches('"').into(),
                });
            }
            telos_doc::directive::ExpectationNamespace::TypeRuntime => {
                let callable = match &exp.target {
                    ExpectationTargetKind::Initializer { callable, .. }
                    | ExpectationTargetKind::Expression { callable, .. } => callable,
                    _ => return Err("runtime type target must be an expression or initializer".to_string()),
                };
                let (store, ty) = telos_semantic::expectations::resolve_expected_type_in_isolated_store(
                    snapshot, &exp.module, callable, &exp.payload,
                )
                .map_err(|err| format!("runtime type oracle: {err}"))?;
                let bundle = telos_semantic::metadata::MetadataExporter::new(
                    &store,
                    None,
                    None,
                    None,
                    telos_type_meta::header::MetadataProfile::RuntimeMinimal,
                )
                .with_project_universe(&snapshot.module_products.universe)
                .build_bundle(&[(&exp.module, "expectation", ty)])
                .map_err(|err| format!("runtime type export: {err}"))?;
                telos_type_meta::validate::validate_metadata_bundle(
                    &bundle,
                    &telos_type_meta::validate::ValidationLimits::default(),
                )
                .map_err(|err| format!("invalid runtime type metadata: {err}"))?;
                let form = bundle
                    .runtime_roots
                    .first()
                    .ok_or_else(|| "expectation root missing".to_string())?
                    .form;
                by_range.entry(target_range()).or_default().push(RuntimeExpectationOracle::IsolatedTypeRuntime {
                    bundle: std::sync::Arc::new(bundle),
                    form,
                });
            }
            telos_doc::directive::ExpectationNamespace::Stdout => {
                let decoded = telos_doc::decode_expectation_string_payload(&exp.payload, exp.is_multiline_literal)?;
                expected_stdout = Some(decoded);
            }
            telos_doc::directive::ExpectationNamespace::Stderr => {
                let decoded = telos_doc::decode_expectation_string_payload(&exp.payload, exp.is_multiline_literal)?;
                expected_err_stream = Some(decoded);
            }
            telos_doc::directive::ExpectationNamespace::Error => {
                let decoded = telos_doc::decode_expectation_string_payload(&exp.payload, exp.is_multiline_literal)?;
                expected_error = Some(decoded);
            }
            _ => {}
        }
    }

    let mut observer = ExpectationObserver::new();
    for (idx, (range, oracles)) in by_range.into_iter().enumerate() {
        observer.register_site(RegisteredObservationSite {
            site_id: u32::try_from(idx).map_err(|_| "site_id overflow".to_string())?,
            range,
            oracles,
        });
    }

    struct BufferOutput(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
    impl telos_core::vm::RuntimeOutput for BufferOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
            self.0.lock().expect("output lock").extend_from_slice(bytes);
            Ok(())
        }
    }

    let captured_buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut vm = toolchain.universe.new_vm().map_err(|err| format!("VM init failed: {err:?}"))?;
    vm.set_output(Box::new(BufferOutput(std::sync::Arc::clone(&captured_buf))));
    vm.expectation_observer = Some(observer);
    let run_result = vm.run_compiled(&program);
    let stdout = String::from_utf8_lossy(&captured_buf.lock().expect("output lock")).into_owned();
    let observer = vm
        .expectation_observer
        .take()
        .ok_or_else(|| "expectation observer missing after run_compiled".to_string())?;
    let observer_errors: Vec<String> = match observer.verify_all_non_vacuous() {
        Ok(()) => Vec::new(),
        Err(errs) => errs.into_iter().map(|e| format!("{e:?}")).collect(),
    };
    let guest_error = run_result.err().map(|e| format!("{e:?}"));

    let stdout_ok = expected_stdout
        .as_ref()
        .is_none_or(|exp| telos_semantic::expectations::matches_expected_stdout(stdout.as_bytes(), exp, false).is_ok());
    let err_stream_ok = expected_err_stream.is_none();
    let error_ok = match (&expected_error, &guest_error) {
        (Some(exp), Some(actual)) => actual.contains(exp),
        (Some(_), None) => false,
        (None, Some(_)) => false,
        (None, None) => true,
    };
    let passed = observer_errors.is_empty() && stdout_ok && err_stream_ok && error_ok;

    Ok(RuntimeExpectationOutcome {
        passed,
        guest_started: true,
        stdout,
        guest_error,
        observer_errors,
    })
}
