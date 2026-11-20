//! Pre-run test plans: selection resolved against the compiler-issued catalog.
//!
//! A plan is made *before* the runtime starts, from the `TEST_CATALOG` section of
//! the artifact that will run (testing spec `catalog-and-planning.md` §8–§10,
//! migration plan T3). It names the catalog entries to run and the ones to leave
//! out, and travels to the runtime as host variables so that a deselected test
//! is skipped before its instance, setup, or generated data exists.
//!
//! Prototype limits: entries are named `Class::method`, which equals the runtime
//! `suite::case` only for suites built with the default name
//! (`TestCatalog.suite`); tags, kinds and policy are not selectable yet; cases
//! registered by hand are outside the catalog and keep the runtime name filter.

use std::collections::BTreeMap;
use telos_compiler_artifact::test_catalog::{TestCatalogEntryV1, TestCatalogSectionV1};

/// Host variable listing catalog entries the plan deselected (`\n`-delimited
/// `Class::method`, leading and trailing newline); the runtime never starts them.
pub const DESELECT_VARIABLE: &str = "ARCHON_TEST_DESELECT";

/// Why a plan could not be made.
#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum PlanError {
    /// An explicit id is not in the artifact that would run.
    #[error("test id `{0}` is not in this artifact's catalog (stale or mistyped plan)")]
    UnknownId(String),
    /// The artifact that would run is no longer the build the plan was made for.
    #[error("stale test plan: `{0}` is not in the artifact about to run; rebuild and plan again")]
    Stale(String),
    /// Explicit ids were requested for a target without a catalog.
    #[error("target `{0}` has no test catalog; `--id` selects compiler-registered `@test` methods only")]
    NoCatalog(String),
}

/// The catalog entries to run and to skip for one target.
#[derive(Debug, Eq, PartialEq)]
pub struct TestPlan {
    /// Entries that run.
    pub selected: Vec<TestCatalogEntryV1>,
    /// Entries the selection left out; they never start.
    pub deselected: Vec<TestCatalogEntryV1>,
}

impl TestPlan {
    /// Selects catalog entries of `target`.
    ///
    /// With `ids` (full lowercase hex test ids) exactly those entries run and the
    /// name filter is ignored. Otherwise an entry runs when `filter` is absent, the
    /// target name contains it, or `<target>::<display name>` does.
    pub fn build(catalog: &TestCatalogSectionV1, target: &str, filter: Option<&str>, ids: &[String]) -> Result<Self, PlanError> {
        let by_id: BTreeMap<String, &TestCatalogEntryV1> = catalog.tests.iter().map(|test| (test.test_id.to_hex(), test)).collect();
        let wanted: Option<Vec<&TestCatalogEntryV1>> = if ids.is_empty() {
            None
        } else {
            Some(
                ids.iter()
                    .map(|id| by_id.get(&id.to_ascii_lowercase()).copied().ok_or_else(|| PlanError::UnknownId(id.clone())))
                    .collect::<Result<_, _>>()?,
            )
        };
        let (mut selected, mut deselected) = (Vec::new(), Vec::new());
        for test in &catalog.tests {
            let chosen = match &wanted {
                Some(wanted) => wanted.iter().any(|entry| entry.entry == test.entry),
                None => filter.is_none_or(|filter| target.contains(filter) || format!("{target}::{}", test.display_name).contains(filter)),
            };
            if chosen { selected.push(test.clone()) } else { deselected.push(test.clone()) }
        }
        Ok(Self { selected, deselected })
    }

    /// Host variables that carry the plan to the runtime.
    ///
    /// Only the deselection travels: a catalog test may be a fixture that the
    /// running program never registers, so "selected" is not something the
    /// runtime can or should enforce.
    pub fn variables(&self) -> BTreeMap<String, String> {
        let mut variables = BTreeMap::new();
        if !self.deselected.is_empty() {
            let names = self.deselected.iter().map(|test| test.display_name.as_str()).collect::<Vec<_>>().join("\n");
            variables.insert(DESELECT_VARIABLE.to_string(), format!("\n{names}\n"));
        }
        variables
    }

    /// Rejects the plan when `artifact` is not the build it was made for (spec §9).
    ///
    /// Every selected and deselected entry must resolve to the same id in the
    /// catalog of the artifact that is about to run; a rebuild between planning
    /// and launch changes the package digest and therefore every id.
    pub fn verify_against(&self, artifact: &TestCatalogSectionV1) -> Result<(), PlanError> {
        for test in self.selected.iter().chain(&self.deselected) {
            artifact.resolve(test.entry, test.test_id).map_err(|_| PlanError::Stale(test.display_name.clone()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> TestCatalogSectionV1 {
        TestCatalogSectionV1::from_targets(
            [1; 32],
            ["alpha", "beta", "gamma"].map(|name| ("tests/main".to_owned(), "Checks".to_owned(), name.to_owned(), 0)),
        )
    }

    fn names(entries: &[TestCatalogEntryV1]) -> Vec<&str> {
        entries.iter().map(|test| test.display_name.as_str()).collect()
    }

    #[test]
    fn no_filter_selects_everything() {
        let plan = TestPlan::build(&catalog(), "runtime", None, &[]).unwrap();
        assert_eq!(plan.selected.len(), 3);
        assert!(plan.deselected.is_empty());
    }

    #[test]
    fn a_name_filter_deselects_the_rest() {
        let plan = TestPlan::build(&catalog(), "runtime", Some("::beta"), &[]).unwrap();
        assert_eq!(names(&plan.selected), ["Checks::beta"]);
        assert_eq!(names(&plan.deselected), ["Checks::alpha", "Checks::gamma"]);
    }

    #[test]
    fn a_filter_naming_the_target_selects_all() {
        let plan = TestPlan::build(&catalog(), "runtime", Some("runtime"), &[]).unwrap();
        assert_eq!(plan.selected.len(), 3);
    }

    #[test]
    fn explicit_ids_win_over_the_filter_and_unknown_ids_are_rejected() {
        let catalog = catalog();
        let gamma = catalog.tests[2].test_id.to_hex();
        let plan = TestPlan::build(&catalog, "runtime", Some("alpha"), std::slice::from_ref(&gamma)).unwrap();
        assert_eq!(names(&plan.selected), ["Checks::gamma"]);
        assert_eq!(TestPlan::build(&catalog, "runtime", None, &["00".repeat(16)]), Err(PlanError::UnknownId("00".repeat(16))));
    }

    #[test]
    fn a_plan_for_another_build_is_rejected() {
        let plan = TestPlan::build(&catalog(), "runtime", Some("::beta"), &[]).unwrap();
        assert_eq!(plan.verify_against(&catalog()), Ok(()));
        let rebuilt = TestCatalogSectionV1::from_targets(
            [2; 32],
            ["alpha", "beta", "gamma"].map(|name| ("tests/main".to_owned(), "Checks".to_owned(), name.to_owned(), 0)),
        );
        assert!(matches!(plan.verify_against(&rebuilt), Err(PlanError::Stale(_))));
    }

    #[test]
    fn variables_are_newline_delimited_for_one_contains_check() {
        let plan = TestPlan::build(&catalog(), "runtime", Some("::beta"), &[]).unwrap();
        let variables = plan.variables();
        assert_eq!(variables[DESELECT_VARIABLE], "\nChecks::alpha\nChecks::gamma\n");
        let all = TestPlan::build(&catalog(), "runtime", None, &[]).unwrap();
        assert!(all.variables().is_empty(), "a full selection sends nothing");
    }
}
