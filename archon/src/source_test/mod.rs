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
