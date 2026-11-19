pub mod extract;
pub mod fixture;
pub mod marker;
pub mod matcher;
pub mod materialize;
pub mod outcome;

use crate::toolchain::Toolchain;
use fixture::{DiscoveredFixture, discover_fixtures};
use materialize::materialize_fixture;
use matcher::{Mismatch, match_fixture};
use outcome::{SourceFixtureResult, SourceOutcome};
use std::path::Path;

/// Runs all discovered source fixtures for a package that match `filter`,
/// returning typed `SourceFixtureResult`s without parsing stderr.
pub fn run_source_fixtures(
    package_name: &str,
    package_root: &Path,
    toolchain: &Toolchain,
    filter: Option<&str>,
) -> Vec<SourceFixtureResult> {
    let discovered = discover_fixtures(package_name, package_root);
    run_discovered_fixtures(&discovered, toolchain, filter)
}

/// Executes a pre-discovered list of source fixtures.
pub fn run_discovered_fixtures(
    discovered: &[DiscoveredFixture],
    toolchain: &Toolchain,
    filter: Option<&str>,
) -> Vec<SourceFixtureResult> {
    let mut results = Vec::new();
    for fix in discovered {
        if let Some(pat) = filter {
            if !fix.test_id.filter_name().contains(pat) {
                continue;
            }
        }
        let outcome = match &fix.validated {
            Err(reason) => SourceOutcome::Failed(vec![Mismatch::FixtureInvalid(reason.clone())]),
            Ok(validated) => {
                let slug = format!(
                    "fixture_{}",
                    fix.test_id
                        .path
                        .join("_")
                        .replace('-', "_")
                );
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

/// Runs the source lane for `archon test` and returns `(passed, failed)`.
pub fn run_source_lane(
    package_name: &str,
    package_root: &Path,
    toolchain: &Toolchain,
    filter: Option<&str>,
    no_run: bool,
) -> (usize, usize) {
    let discovered = discover_fixtures(package_name, package_root);
    if discovered.is_empty() || no_run {
        return (0, 0);
    }

    let results = run_discovered_fixtures(&discovered, toolchain, filter);
    let filtered_out = discovered.len().saturating_sub(results.len());
    println!("running source fixtures for `{package_name}`");

    let mut passed = 0usize;
    let mut failed = 0usize;
    for res in &results {
        let record = res.to_case_record();
        match &record.status {
            crate::harness::CaseStatus::Pass => {
                passed += 1;
            }
            crate::harness::CaseStatus::Fail(msg) => {
                failed += 1;
                println!("  FAIL {}::{}::{}: {msg}", package_name, record.suite, record.case);
            }
            crate::harness::CaseStatus::Skip(_) => {}
        }
    }
    println!("  source: {passed} passed, {failed} failed, 0 skipped, {filtered_out} filtered out");
    (passed, failed)
}
