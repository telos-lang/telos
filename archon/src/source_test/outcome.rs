use super::fixture::SourceTestId;
use super::matcher::Mismatch;
use crate::harness::{CaseRecord, CaseStatus};
use crate::test_identity::TestIdentity;

/// Rust mirror of `packages/universe/src/testing/outcome.telos::TestOutcome` (D5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TestOutcomeKind {
    Passed,
    Failed,
    Skipped,
    TimedOut,
    Crashed,
    Cancelled,
}

impl TestOutcomeKind {
    pub const ALL: [TestOutcomeKind; 6] = [
        TestOutcomeKind::Passed,
        TestOutcomeKind::Failed,
        TestOutcomeKind::Skipped,
        TestOutcomeKind::TimedOut,
        TestOutcomeKind::Crashed,
        TestOutcomeKind::Cancelled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            TestOutcomeKind::Passed => "Passed",
            TestOutcomeKind::Failed => "Failed",
            TestOutcomeKind::Skipped => "Skipped",
            TestOutcomeKind::TimedOut => "TimedOut",
            TestOutcomeKind::Crashed => "Crashed",
            TestOutcomeKind::Cancelled => "Cancelled",
        }
    }
}

/// Typed outcome of running a single source fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceOutcome {
    Passed,
    Failed(Vec<Mismatch>),
}

impl SourceOutcome {
    pub fn kind(&self) -> TestOutcomeKind {
        match self {
            SourceOutcome::Passed => TestOutcomeKind::Passed,
            SourceOutcome::Failed(_) => TestOutcomeKind::Failed,
        }
    }
}

/// Completed source fixture result with structural identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceFixtureResult {
    pub test_id: SourceTestId,
    pub outcome: SourceOutcome,
}

impl SourceFixtureResult {
    /// Lane-neutral identity of the fixture this result belongs to.
    pub fn identity(&self) -> TestIdentity {
        self.test_id.identity()
    }

    pub fn to_case_record(&self) -> CaseRecord {
        let status = match &self.outcome {
            SourceOutcome::Passed => CaseStatus::Pass,
            SourceOutcome::Failed(mismatches) => {
                let summary = mismatches.iter().map(Mismatch::describe).collect::<Vec<_>>().join("; ");
                CaseStatus::Fail(summary)
            }
        };
        CaseRecord {
            test_id: Some(self.test_id.stable_id.to_hex()),
            suite: self.test_id.suite_name(),
            case: self.test_id.case_name(),
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn outcome_kind_matches_universe_testing_outcome_telos() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/universe/src/testing/outcome.telos");
        let content = std::fs::read_to_string(&path).expect("read packages/universe/src/testing/outcome.telos");
        let start = content.find("data TestOutcome {").expect("TestOutcome enum in outcome.telos");
        let block = &content[start..];
        let close = block.find('}').expect("closing brace of TestOutcome");
        let body = &block[..close];

        let mut telos_variants = Vec::new();
        for line in body.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("//") {
                continue;
            }
            if let Some((name, _)) = trimmed.split_once('(') {
                telos_variants.push(name.trim().to_string());
            }
        }

        let rust_variants: Vec<String> = TestOutcomeKind::ALL.iter().map(|k| k.name().to_string()).collect();
        assert_eq!(telos_variants, rust_variants, "Rust TestOutcomeKind must match Telos TestOutcome");
    }
}
