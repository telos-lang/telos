//! The Archon test harness: result protocol, capture, and aggregation.
//!
//! A test binary registers its cases explicitly with the `testkit` library
//! and asks `Harness.run` to execute them. The harness reports each case on a
//! dedicated channel: a line starting with [`RECORD_PREFIX`], followed by
//! tab-separated `kind`, `suite`, `case`, and `message` fields. Every other
//! line the binary prints is ordinary program output and is forwarded
//! untouched, so structured results are never recovered by scraping free-form
//! output.

use phalcom_core::vm::RuntimeOutput;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

/// Marks a protocol record line.
pub const RECORD_PREFIX: &str = "##archon-test";

/// How one case ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseStatus {
    /// The case body returned normally.
    Pass,
    /// The case body raised; carries the error message.
    Fail(String),
    /// The case was registered as skipped; carries the reason.
    Skip(String),
}

/// One reported case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseRecord {
    /// Suite the case belongs to.
    pub suite: String,
    /// Case name within its suite.
    pub case: String,
    /// Outcome.
    pub status: CaseStatus,
}

impl CaseRecord {
    /// The fully qualified name `<target>::<suite>::<case>`.
    pub fn qualified_name(&self, target: &str) -> String {
        format!("{target}::{}::{}", self.suite, self.case)
    }
}

/// Parses one output line as a protocol record.
///
/// Returns `None` for ordinary output and for records of unknown kind or
/// shape: a malformed record is program output, never a silent pass.
pub fn parse_record(line: &str) -> Option<CaseRecord> {
    let mut fields = line.strip_prefix(RECORD_PREFIX)?.strip_prefix('\t')?.splitn(4, '\t');
    let kind = fields.next()?;
    let suite = fields.next()?.to_owned();
    let case = fields.next()?.to_owned();
    let message = fields.next().unwrap_or("").to_owned();
    let status = match kind {
        "pass" => CaseStatus::Pass,
        "fail" => CaseStatus::Fail(message),
        "skip" => CaseStatus::Skip(message),
        _ => return None,
    };
    Some(CaseRecord { suite, case, status })
}

#[derive(Default)]
struct Captured {
    pending: Vec<u8>,
    records: Vec<CaseRecord>,
}

/// Read side of a [`HarnessSink`], usable after the sink moved into a VM.
#[derive(Clone)]
pub struct HarnessHandle {
    captured: Arc<Mutex<Captured>>,
}

impl HarnessHandle {
    /// Records collected so far, in report order.
    pub fn records(&self) -> Vec<CaseRecord> {
        self.captured.lock().expect("harness capture").records.clone()
    }
}

/// Output sink that peels protocol records off the stream and forwards the rest.
pub struct HarnessSink<W: Write + Send> {
    captured: Arc<Mutex<Captured>>,
    forward: W,
}

impl<W: Write + Send> HarnessSink<W> {
    /// A sink forwarding program output to `forward`.
    pub fn new(forward: W) -> Self {
        Self {
            captured: Arc::default(),
            forward,
        }
    }

    /// A handle to read the captured records.
    pub fn handle(&self) -> HarnessHandle {
        HarnessHandle {
            captured: Arc::clone(&self.captured),
        }
    }

    fn dispatch_line(&mut self, line: &[u8]) -> io::Result<()> {
        let text = String::from_utf8_lossy(line);
        let trimmed = text.trim_end_matches(['\n', '\r']);
        match parse_record(trimmed) {
            Some(record) => {
                self.captured.lock().expect("harness capture").records.push(record);
                Ok(())
            }
            None => self.forward.write_all(line),
        }
    }
}

impl<W: Write + Send> RuntimeOutput for HarnessSink<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut pending = std::mem::take(&mut self.captured.lock().expect("harness capture").pending);
        pending.extend_from_slice(bytes);
        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            self.dispatch_line(&line)?;
        }
        self.captured.lock().expect("harness capture").pending = pending;
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        let rest = std::mem::take(&mut self.captured.lock().expect("harness capture").pending);
        if !rest.is_empty() {
            self.dispatch_line(&rest)?;
        }
        self.forward.flush()
    }
}

/// Whether a qualified case name is selected by `filter` (a substring match).
pub fn matches_filter(qualified: &str, filter: Option<&str>) -> bool {
    filter.is_none_or(|filter| qualified.contains(filter))
}

/// The aggregated result of one test binary.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct TargetReport {
    /// Cases that passed.
    pub passed: usize,
    /// Failed cases: qualified name and message.
    pub failed: Vec<(String, String)>,
    /// Skipped cases: qualified name and reason.
    pub skipped: Vec<(String, String)>,
    /// Cases reported but excluded by the filter.
    pub filtered: usize,
}

impl TargetReport {
    /// Aggregates `records` of the test target `target` under `filter`.
    ///
    /// Cases the filter excludes are counted but never decide the outcome.
    pub fn aggregate(target: &str, records: &[CaseRecord], filter: Option<&str>) -> Self {
        let mut report = Self::default();
        for record in records {
            let name = record.qualified_name(target);
            if !matches_filter(&name, filter) {
                report.filtered += 1;
                continue;
            }
            match &record.status {
                CaseStatus::Pass => report.passed += 1,
                CaseStatus::Fail(message) => report.failed.push((name, message.clone())),
                CaseStatus::Skip(reason) => report.skipped.push((name, reason.clone())),
            }
        }
        report
    }

    /// Whether every selected case passed or was skipped.
    pub fn is_success(&self) -> bool {
        self.failed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: &str, suite: &str, case: &str, message: &str) -> String {
        format!("{RECORD_PREFIX}\t{kind}\t{suite}\t{case}\t{message}")
    }

    #[test]
    fn records_round_trip_and_unknown_lines_are_not_records() {
        assert_eq!(
            parse_record(&record("fail", "core", "basic", "FAILED: x\twith tab")),
            Some(CaseRecord {
                suite: "core".into(),
                case: "basic".into(),
                status: CaseStatus::Fail("FAILED: x\twith tab".into()),
            })
        );
        assert_eq!(
            parse_record(&record("pass", "core", "basic", "")).map(|record| record.status),
            Some(CaseStatus::Pass)
        );
        assert_eq!(parse_record("PASS legacy-marker"), None, "a free-form PASS line is not a result");
        assert_eq!(parse_record(&record("wat", "core", "basic", "")), None, "an unknown kind is not a result");
        assert_eq!(
            parse_record(&format!("{RECORD_PREFIX}\tpass\tonly-suite")),
            None,
            "a truncated record is not a result"
        );
    }

    #[test]
    fn the_sink_separates_records_from_program_output_across_write_boundaries() {
        let mut sink = HarnessSink::new(Vec::new());
        let handle = sink.handle();
        let stream = format!("hello\n{}\nmid", record("pass", "s", "c", ""));
        let (first, second) = stream.split_at(stream.len() - 6);
        sink.write(first.as_bytes()).unwrap();
        sink.write(second.as_bytes()).unwrap();
        sink.write(b"dle\n").unwrap();
        sink.flush().unwrap();
        assert_eq!(handle.records().len(), 1);
        assert_eq!(String::from_utf8(sink.forward.clone()).unwrap(), "hello\nmiddle\n");
    }

    #[test]
    fn aggregation_fails_on_any_selected_failure_and_ignores_filtered_cases() {
        let records = vec![
            CaseRecord {
                suite: "a".into(),
                case: "ok".into(),
                status: CaseStatus::Pass,
            },
            CaseRecord {
                suite: "a".into(),
                case: "bad".into(),
                status: CaseStatus::Fail("boom".into()),
            },
            CaseRecord {
                suite: "b".into(),
                case: "later".into(),
                status: CaseStatus::Skip("todo".into()),
            },
        ];
        let all = TargetReport::aggregate("runtime", &records, None);
        assert_eq!((all.passed, all.failed.len(), all.skipped.len()), (1, 1, 1));
        assert!(!all.is_success());
        let filtered = TargetReport::aggregate("runtime", &records, Some("::ok"));
        assert_eq!((filtered.passed, filtered.filtered), (1, 2));
        assert!(filtered.is_success(), "a failure outside the filter does not decide the outcome");
        assert_eq!(all.failed[0].0, "runtime::a::bad");
    }
}
