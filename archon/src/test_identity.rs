//! Lane-neutral test identity shared by Archon's runtime and source lanes.
//!
//! The runtime lane identifies a case by `(target, suite, case)`; the source lane
//! identifies a fixture by `(package, fixture path)`. Both normalize into
//! [`TestIdentity`], the Rust mirror of `packages/universe/src/testing/identity.telos::TestId`,
//! so planning (`--list`), filtering, and reporting treat the lanes uniformly while
//! they remain separate execution mechanisms.

/// Execution lane of a test, mirroring `TestLane` in `identity.telos`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum TestLane {
    /// A case registered with the testkit `Harness` and run in the VM.
    Runtime,
    /// A compiler-diagnostic fixture under `tests/source`.
    Source,
}

/// Immutable structural identity of one test, independent of its lane.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TestIdentity {
    /// Lane that executes the test.
    pub lane: TestLane,
    /// Owning namespace: the test target name (runtime) or package name (source).
    pub namespace: String,
    /// Path inside the namespace: `[suite, case]` (runtime) or fixture segments (source).
    pub path: Vec<String>,
}

impl TestIdentity {
    /// Identity of a runtime-lane case.
    pub fn runtime(target: &str, suite: &str, case: &str) -> Self {
        Self {
            lane: TestLane::Runtime,
            namespace: target.to_string(),
            path: vec![suite.to_string(), case.to_string()],
        }
    }

    /// Identity of a source-lane fixture.
    pub fn source(package: &str, path: Vec<String>) -> Self {
        Self {
            lane: TestLane::Source,
            namespace: package.to_string(),
            path,
        }
    }

    /// Canonical filterable name: `<target>::<suite>::<case>` for runtime and
    /// `<package>::source::<group>/<name>` for source.
    pub fn filter_name(&self) -> String {
        match self.lane {
            TestLane::Runtime => format!("{}::{}", self.namespace, self.path.join("::")),
            TestLane::Source => format!("{}::source::{}", self.namespace, self.path.join("/")),
        }
    }

    /// Legacy report suite name: the runtime suite, or `source[:<group>]`.
    pub fn suite_name(&self) -> String {
        match self.lane {
            TestLane::Runtime => self.path.first().cloned().unwrap_or_default(),
            TestLane::Source if self.path.len() > 1 => format!("source:{}", self.path[..self.path.len() - 1].join("/")),
            TestLane::Source => "source".to_string(),
        }
    }

    /// Legacy report case name: the last path segment.
    pub fn case_name(&self) -> String {
        self.path.last().cloned().unwrap_or_default()
    }

    /// Whether `filter` (a substring of [`filter_name`](Self::filter_name)) selects this
    /// test; `None` selects everything.
    pub fn selected_by(&self, filter: Option<&str>) -> bool {
        filter.is_none_or(|pattern| self.filter_name().contains(pattern))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_names_follow_target_suite_case() {
        let id = TestIdentity::runtime("runtime", "math", "adds");
        assert_eq!(id.filter_name(), "runtime::math::adds");
        assert_eq!((id.suite_name().as_str(), id.case_name().as_str()), ("math", "adds"));
    }

    #[test]
    fn source_names_follow_package_source_path() {
        let id = TestIdentity::source("pkg", vec!["dogfood".into(), "return-mismatch".into()]);
        assert_eq!(id.filter_name(), "pkg::source::dogfood/return-mismatch");
        assert_eq!((id.suite_name().as_str(), id.case_name().as_str()), ("source:dogfood", "return-mismatch"));
        let flat = TestIdentity::source("pkg", vec!["solo".into()]);
        assert_eq!(flat.suite_name(), "source");
    }

    #[test]
    fn lanes_never_collide_and_filters_select_by_substring() {
        let runtime = TestIdentity::runtime("pkg", "source", "x");
        let source = TestIdentity::source("pkg", vec!["x".into()]);
        assert_ne!(runtime, source);
        assert!(source.selected_by(Some("::source::x")));
        assert!(source.selected_by(None));
        assert!(!source.selected_by(Some("other")));
    }
}
