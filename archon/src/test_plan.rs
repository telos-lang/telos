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
use telos_compiler_artifact::test_catalog_v2::{
    ArtifactIdentity, StableTestId, TestCatalogEntryV2, TestCatalogSectionV2, TestEntryId, TestTargetIdentityV2,
};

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
    /// Invalid `--shard` specification.
    #[error("invalid `--shard` value `{0}`: expected `INDEX/TOTAL` with `1 <= INDEX <= TOTAL`")]
    InvalidShard(String),
}

/// 1-based shard partition (`INDEX/TOTAL`) over deterministic catalog order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TestShardSpec {
    pub index: usize,
    pub total: usize,
}

impl TestShardSpec {
    pub fn parse(raw: &str) -> Result<Self, PlanError> {
        let Some((left, right)) = raw.split_once('/') else {
            return Err(PlanError::InvalidShard(raw.to_string()));
        };
        let Ok(index) = left.parse::<usize>() else {
            return Err(PlanError::InvalidShard(raw.to_string()));
        };
        let Ok(total) = right.parse::<usize>() else {
            return Err(PlanError::InvalidShard(raw.to_string()));
        };
        if total == 0 || index == 0 || index > total {
            return Err(PlanError::InvalidShard(raw.to_string()));
        }
        Ok(Self { index, total })
    }
}

/// Full structured selection options over a V2 test catalog.
#[derive(Clone, Debug, Default)]
pub struct TestPlanOptions<'a> {
    pub filter: Option<&'a str>,
    pub ids: &'a [String],
    pub tags: &'a [String],
    pub kinds: &'a [telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2],
    pub only_failed_ids: Option<&'a std::collections::BTreeSet<String>>,
    pub shard: Option<TestShardSpec>,
}

/// Applies the lane-neutral case selectors in their canonical order:
/// explicit id -> previous-failure history -> text filter -> shard. Callers
/// supply `metadata_selected` for lane-specific static selectors such as
/// runtime tag/kind constraints. The shard cursor advances only for entries
/// surviving every earlier restriction.
pub(crate) fn common_case_selected(
    test_id_hex: &str,
    ids: &[String],
    only_failed_ids: Option<&std::collections::BTreeSet<String>>,
    filter_selected: bool,
    metadata_selected: bool,
    shard: Option<TestShardSpec>,
    shard_cursor: &mut usize,
) -> bool {
    let id_selected = ids.is_empty() || ids.iter().any(|id| id.eq_ignore_ascii_case(test_id_hex));
    let failed_selected = only_failed_ids.is_none_or(|failed| failed.contains(test_id_hex));
    let pre_shard = metadata_selected && id_selected && failed_selected && filter_selected;
    if !pre_shard {
        return false;
    }
    let selected = shard.is_none_or(|shard| (*shard_cursor % shard.total) + 1 == shard.index);
    *shard_cursor += 1;
    selected
}

/// The catalog entries to run and to skip for one target.
#[derive(Debug, Eq, PartialEq)]
pub struct TestPlan {
    /// Entries that run.
    pub selected: Vec<TestCatalogEntryV1>,
    /// Entries the selection left out; they never start.
    pub deselected: Vec<TestCatalogEntryV1>,
}

/// A typed plan for the V2 catalog. Unlike [`TestPlan`], this plan binds
/// persistent `StableTestId` selection to one `ArtifactIdentity` and
/// artifact-bound `TestEntryId` execution authority.
#[derive(Debug, Eq, PartialEq)]
pub struct TestPlanV2 {
    /// Logical target identity for which the plan was created.
    pub target: TestTargetIdentityV2,
    /// Concrete build generation against which every `entry_id` was issued.
    pub artifact_identity: ArtifactIdentity,
    /// Entries selected for execution.
    pub selected: Vec<TestCatalogEntryV2>,
    /// Entries excluded before runtime startup.
    pub deselected: Vec<TestCatalogEntryV2>,
}

impl TestPlanV2 {
    /// Selects V2 entries by intersecting explicit stable test ids with the
    /// stable textual identity filter.
    pub fn build(catalog: &TestCatalogSectionV2, target: &str, filter: Option<&str>, ids: &[String]) -> Result<Self, PlanError> {
        Self::build_with_selectors(catalog, target, filter, ids, &[], &[])
    }

    /// Selects V2 entries and intersects the candidate set with every requested tag.
    ///
    /// Explicit ids establish the initial candidate set; tags still narrow that
    /// set, matching the common compositional selector model.
    pub fn build_with_tags(
        catalog: &TestCatalogSectionV2,
        target: &str,
        filter: Option<&str>,
        ids: &[String],
        tags: &[String],
    ) -> Result<Self, PlanError> {
        Self::build_with_selectors(catalog, target, filter, ids, tags, &[])
    }

    /// Selects V2 entries intersecting identity/filter, tags, and registration kinds.
    pub fn build_with_selectors(
        catalog: &TestCatalogSectionV2,
        target: &str,
        filter: Option<&str>,
        ids: &[String],
        tags: &[String],
        kinds: &[telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2],
    ) -> Result<Self, PlanError> {
        let mut cursor = 0usize;
        Self::build_with_options(
            catalog,
            target,
            &TestPlanOptions {
                filter,
                ids,
                tags,
                kinds,
                only_failed_ids: None,
                shard: None,
            },
            &mut cursor,
        )
    }

    /// Selects V2 entries using full structured selection (`--id`, `--tag`,
    /// `--kind`, `--failed`, `--shard`, and `--filter`).
    pub fn build_with_options(
        catalog: &TestCatalogSectionV2,
        target: &str,
        options: &TestPlanOptions<'_>,
        shard_cursor: &mut usize,
    ) -> Result<Self, PlanError> {
        let by_id: BTreeMap<String, &TestCatalogEntryV2> = catalog
            .registrations
            .iter()
            .map(|entry| (entry.test_id.to_hex(), entry))
            .collect();
        if !options.ids.is_empty() {
            for id in options.ids {
                if !by_id.contains_key(&id.to_ascii_lowercase()) {
                    return Err(PlanError::UnknownId(id.clone()));
                }
            }
        }
        let mut selected = Vec::new();
        let mut deselected = Vec::new();
        for entry in &catalog.registrations {
            let identity = format!("{target}::{}::{}::{}", entry.module, entry.owner, entry.selector);
            let tags_selected = options.tags.iter().all(|required| entry.tags.iter().any(|tag| tag == required));
            let kind_selected = options.kinds.is_empty() || options.kinds.contains(&entry.kind);
            let filter_selected = options
                .filter
                .is_none_or(|filter| target.contains(filter) || identity.contains(filter));
            let selected_by_common = common_case_selected(
                &entry.test_id.to_hex(),
                options.ids,
                options.only_failed_ids,
                filter_selected,
                tags_selected && kind_selected,
                options.shard,
                shard_cursor,
            );
            if selected_by_common {
                selected.push(entry.clone());
            } else {
                deselected.push(entry.clone());
            }
        }
        Ok(Self {
            target: catalog.target.clone(),
            artifact_identity: catalog.artifact_identity,
            selected,
            deselected,
        })
    }

    /// Rejects a plan made for a different artifact generation or target.
    pub fn verify_against(&self, catalog: &TestCatalogSectionV2) -> Result<(), PlanError> {
        if self.artifact_identity != catalog.artifact_identity || self.target != catalog.target {
            return Err(PlanError::Stale(self.target.role.display_role()));
        }
        let entries: BTreeMap<(StableTestId, TestEntryId), &TestCatalogEntryV2> = catalog
            .registrations
            .iter()
            .map(|entry| ((entry.test_id, entry.entry_id), entry))
            .collect();
        for entry in self.selected.iter().chain(&self.deselected) {
            if entries.get(&(entry.test_id, entry.entry_id)) != Some(&entry) {
                return Err(PlanError::Stale(format!("{}::{}::{}", entry.module, entry.owner, entry.selector)));
            }
        }
        Ok(())
    }
}

impl TestPlan {
    /// Selects catalog entries of `target`.
    ///
    /// Explicit ids and the textual name filter are independent restrictions:
    /// when both are present an entry must satisfy both. The textual filter
    /// matches the target name or `<target>::<display name>`.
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
            let id_selected = match &wanted {
                Some(wanted) => wanted.iter().any(|entry| entry.entry == test.entry),
                None => true,
            };
            let filter_selected =
                filter.is_none_or(|filter| target.contains(filter) || format!("{target}::{}", test.display_name).contains(filter));
            if id_selected && filter_selected {
                selected.push(test.clone());
            } else {
                deselected.push(test.clone());
            }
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
            artifact
                .resolve(test.entry, test.test_id)
                .map_err(|_| PlanError::Stale(test.display_name.clone()))?;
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
    fn explicit_ids_intersect_the_filter_and_unknown_ids_are_rejected() {
        let catalog = catalog();
        let gamma = catalog.tests[2].test_id.to_hex();
        let plan = TestPlan::build(&catalog, "runtime", Some("alpha"), std::slice::from_ref(&gamma)).unwrap();
        assert!(plan.selected.is_empty());
        assert_eq!(names(&plan.deselected), ["Checks::alpha", "Checks::beta", "Checks::gamma"]);
        assert_eq!(
            TestPlan::build(&catalog, "runtime", None, &["00".repeat(16)]),
            Err(PlanError::UnknownId("00".repeat(16)))
        );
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

    fn catalog_v2() -> TestCatalogSectionV2 {
        TestCatalogSectionV2::from_entries(
            [3; 32],
            [
                (
                    telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test,
                    "tests/main".into(),
                    "Checks".into(),
                    "alpha()".into(),
                    0,
                    0,
                ),
                (
                    telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property,
                    "tests/main".into(),
                    "Checks".into(),
                    "prop(_)".into(),
                    1,
                    1,
                ),
            ],
        )
    }

    #[test]
    fn v2_plan_preserves_kind_and_identity() {
        let catalog = catalog_v2();
        let plan = TestPlanV2::build(&catalog, "runtime", Some("prop(_)"), &[]).unwrap();
        assert_eq!(plan.selected.len(), 1);
        assert_eq!(
            plan.selected[0].kind,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property
        );
        assert_eq!(plan.selected[0].occurrence, 1);
        assert_eq!(plan.selected[0].parameter_count, 1);
        assert_eq!(plan.deselected.len(), 1);
    }

    #[test]
    fn v2_plan_explicit_ids_intersect_filter_and_detect_stale_catalogs() {
        let catalog = catalog_v2();
        let id = catalog.registrations[1].test_id.to_hex();
        let plan = TestPlanV2::build(&catalog, "runtime", Some("alpha"), &[id]).unwrap();
        assert!(plan.selected.is_empty());
        assert_eq!(plan.deselected.len(), 2);
        assert_eq!(plan.verify_against(&catalog), Ok(()));

        let rebuilt = catalog.with_artifact_identity(ArtifactIdentity([9; 32]));
        assert_eq!(
            catalog.registrations[1].test_id, rebuilt.registrations[1].test_id,
            "stable test id survives artifact rebuild"
        );
        assert_ne!(
            catalog.registrations[1].entry_id, rebuilt.registrations[1].entry_id,
            "artifact-local entry id rotates on rebuild"
        );
        assert!(matches!(plan.verify_against(&rebuilt), Err(PlanError::Stale(_))));
    }
}
