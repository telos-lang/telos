//! The Archon test harness: result protocol, capture, and aggregation.
//!
//! A test binary reports structured events with `System.hostEmit("test-event", ...)`
//! on a channel separate from program output. Every line the binary prints is
//! ordinary program output and is forwarded untouched, so structured results are
//! never recovered by scraping free-form output.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use telos_core::vm::{HostEventSink, RuntimeOutput};

/// How one case ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseStatus {
    /// The case body returned normally.
    Pass,
    /// The case body raised; carries the error message.
    Fail(String),
    /// The case was registered as skipped; carries the reason.
    Skip(String),
    /// The case exceeded its time budget (event channel only); carries the phase.
    TimedOut(String),
    /// The case crashed (event channel only); carries the crash kind.
    Crashed(String),
    /// The case was cancelled before finishing (event channel only); carries the reason.
    Cancelled(String),
}

impl CaseStatus {
    /// Report label for abnormal terminal statuses; `None` for pass, fail and skip.
    pub fn abnormal_label(&self) -> Option<&'static str> {
        match self {
            CaseStatus::TimedOut(_) => Some("TIMEOUT"),
            CaseStatus::Crashed(_) => Some("CRASH"),
            CaseStatus::Cancelled(_) => Some("CANCELLED"),
            _ => None,
        }
    }
}

/// Protocol name `Harness.runFromHost` passes to `System.hostEmit`.
pub const EVENT_CHANNEL: &str = "test-event";

/// Kind of one structured test event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    /// The run began.
    RunStarted,
    /// One case began.
    TestStarted,
    /// Terminal: passed.
    Passed,
    /// Terminal: failed.
    Failed,
    /// Terminal: skipped.
    Skipped,
    /// Terminal: timed out.
    TimedOut,
    /// Terminal: crashed.
    Crashed,
    /// Terminal: cancelled.
    Cancelled,
    /// The run ended.
    RunFinished,
}

impl EventKind {
    /// Whether this event terminates one concrete TestInstance.
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Passed | Self::Failed | Self::Skipped | Self::TimedOut | Self::Crashed | Self::Cancelled
        )
    }
}

/// One decoded structured event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventRecord {
    /// What happened.
    pub kind: EventKind,
    /// Run identity key.
    pub run: String,
    /// Stable logical test id for direct-entry events. Legacy harness events
    /// have no stable id and retain `None`.
    pub test_id: Option<String>,
    /// Suite name (empty for run-level events).
    pub suite: String,
    /// Case name (empty for run-level events).
    pub case: String,
    /// Instance ordinal within the run.
    pub ordinal: u64,
    /// Message, reason, phase or crash kind; empty when the kind carries none.
    pub detail: String,
}

fn unescape_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut chars = field.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn escape_field(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    for ch in field.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

/// Encodes one structured event in the versioned tab-separated wire format.
pub fn encode_event(event: &EventRecord) -> String {
    let kind = match event.kind {
        EventKind::RunStarted => "run_started",
        EventKind::TestStarted => "test_started",
        EventKind::Passed => "passed",
        EventKind::Failed => "failed",
        EventKind::Skipped => "skipped",
        EventKind::TimedOut => "timed_out",
        EventKind::Crashed => "crashed",
        EventKind::Cancelled => "cancelled",
        EventKind::RunFinished => "run_finished",
    };
    match &event.test_id {
        Some(test_id) => format!(
            "v2\t{kind}\t{}\t{}\t{}\t{}\t{}\t{}",
            escape_field(&event.run),
            escape_field(test_id),
            escape_field(&event.suite),
            escape_field(&event.case),
            event.ordinal,
            escape_field(&event.detail),
        ),
        None => format!(
            "v1\t{kind}\t{}\t{}\t{}\t{}\t{}",
            escape_field(&event.run),
            escape_field(&event.suite),
            escape_field(&event.case),
            event.ordinal,
            escape_field(&event.detail),
        ),
    }
}

/// Decodes one versioned `test-event` payload.
///
/// V1 is the legacy run/suite/case/ordinal transport. V2 inserts the stable
/// TestId after the run identity so direct-entry events carry exact
/// TestInstance correlation authority instead of reconstructing it from display
/// text. Fields remain tab-separated with escaped control characters.
///
/// Returns `None` for an unknown version, kind, malformed StableTestId, or shape.
pub fn parse_event(payload: &str) -> Option<EventRecord> {
    let mut fields = payload.split('\t');
    let version = fields.next()?;
    let kind = match fields.next()? {
        "run_started" => EventKind::RunStarted,
        "test_started" => EventKind::TestStarted,
        "passed" => EventKind::Passed,
        "failed" => EventKind::Failed,
        "skipped" => EventKind::Skipped,
        "timed_out" => EventKind::TimedOut,
        "crashed" => EventKind::Crashed,
        "cancelled" => EventKind::Cancelled,
        "run_finished" => EventKind::RunFinished,
        _ => return None,
    };
    let run = unescape_field(fields.next()?);
    let test_id = match version {
        "v1" => None,
        "v2" => {
            let test_id = unescape_field(fields.next()?);
            if test_id.len() != 32 || !test_id.chars().all(|ch| ch.is_ascii_hexdigit()) {
                return None;
            }
            Some(test_id.to_ascii_lowercase())
        }
        _ => return None,
    };
    let suite = unescape_field(fields.next()?);
    let case = unescape_field(fields.next()?);
    let ordinal = fields.next()?.parse().ok()?;
    let detail = unescape_field(fields.next().unwrap_or(""));
    if fields.next().is_some() {
        return None;
    }
    if matches!(
        kind,
        EventKind::TestStarted | EventKind::Passed | EventKind::Failed | EventKind::Skipped | EventKind::TimedOut | EventKind::Crashed | EventKind::Cancelled
    ) && test_id.as_deref() == Some("")
    {
        return None;
    }
    Some(EventRecord {
        kind,
        run,
        test_id,
        suite,
        case,
        ordinal,
        detail,
    })
}

/// Validates the lifecycle prefix produced for one direct-entry TestInstance.
///
/// Direct execution owns its lifecycle boundaries. A completed stream is
/// `TestStarted -> terminal`; an abruptly terminated worker may expose only
/// the initial `TestStarted`. Empty input is valid only as a pre-start
/// infrastructure failure. Every observed event must carry the exact planned
/// run/TestId/ordinal and presentation coordinates.
pub fn validate_direct_event_prefix(
    events: &[EventRecord],
    expected_run: &str,
    expected_test_id: &str,
    expected_ordinal: u64,
    expected_suite: &str,
    expected_case: &str,
) -> Result<(), String> {
    if events.len() > 2 {
        return Err("direct test instance emitted more than one lifecycle terminal".to_string());
    }
    let expected_test_id = expected_test_id.to_ascii_lowercase();
    for event in events {
        if event.run != expected_run
            || event.test_id.as_deref() != Some(expected_test_id.as_str())
            || event.ordinal != expected_ordinal
            || event.suite != expected_suite
            || event.case != expected_case
        {
            return Err("direct test lifecycle event identity does not match the selected TestInstance".to_string());
        }
    }
    let Some(started) = events.first() else {
        return Ok(());
    };
    if started.kind != EventKind::TestStarted {
        return Err("direct test lifecycle must begin with TestStarted".to_string());
    }
    if let Some(terminal) = events.get(1)
        && !terminal.kind.is_terminal()
    {
        return Err("direct test lifecycle may contain only one terminal event after TestStarted".to_string());
    }
    Ok(())
}

impl EventRecord {
    /// The terminal case record this event reports, or `None` for non-terminal events.
    pub fn case_record(&self) -> Option<CaseRecord> {
        let status = match self.kind {
            EventKind::Passed => CaseStatus::Pass,
            EventKind::Failed => CaseStatus::Fail(self.detail.clone()),
            EventKind::Skipped => CaseStatus::Skip(self.detail.clone()),
            EventKind::TimedOut => CaseStatus::TimedOut(self.detail.clone()),
            EventKind::Crashed => CaseStatus::Crashed(self.detail.clone()),
            EventKind::Cancelled => CaseStatus::Cancelled(self.detail.clone()),
            EventKind::RunStarted | EventKind::TestStarted | EventKind::RunFinished => return None,
        };
        Some(CaseRecord {
            test_id: self.test_id.clone(),
            suite: self.suite.clone(),
            case: self.case.clone(),
            status,
        })
    }
}

/// One reported case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseRecord {
    /// Stable logical test id when the producing protocol carried one.
    pub test_id: Option<String>,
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

#[derive(Default)]
struct Captured {
    pending: Vec<u8>,
    records: Vec<CaseRecord>,
    events: Vec<EventRecord>,
    protocol_errors: Vec<String>,
}

/// Read side of a [`HarnessSink`], usable after the sink moved into a VM.
#[derive(Clone)]
pub struct HarnessHandle {
    captured: Arc<Mutex<Captured>>,
}

impl HarnessHandle {
    /// Case records collected so far, in report order, from the structured event channel.
    pub fn records(&self) -> Vec<CaseRecord> {
        self.captured.lock().expect("harness capture").records.clone()
    }

    /// Structured events received so far, in arrival order.
    pub fn events(&self) -> Vec<EventRecord> {
        self.captured.lock().expect("harness capture").events.clone()
    }

    /// Structured-channel decoding failures. A malformed event is a protocol
    /// failure, never ordinary target output and never an implicit pass.
    pub fn protocol_errors(&self) -> Vec<String> {
        self.captured.lock().expect("harness capture").protocol_errors.clone()
    }
}

/// Receives `System.hostEmit` events and decodes them into the shared capture.
pub struct EventChannel {
    captured: Arc<Mutex<Captured>>,
    clock: Option<crate::supervise::CaseClock>,
}

impl EventChannel {
    /// Also tracks the executing case on `clock`, which a watchdog reads to enforce timeouts.
    pub fn with_clock(mut self, clock: crate::supervise::CaseClock) -> Self {
        self.clock = Some(clock);
        self
    }

    /// Records one already-decoded event through the same capture path used by
    /// guest `System.hostEmit` events.
    ///
    /// Direct-entry execution uses this to synthesize lifecycle boundaries at
    /// the host without round-tripping them through guest text or wire parsing.
    pub fn record(&mut self, event: EventRecord) {
        if let Some(clock) = &self.clock {
            match event.kind {
                EventKind::TestStarted => clock.start(),
                _ if event.case_record().is_some() => clock.clear(),
                _ => {}
            }
        }
        let mut captured = self.captured.lock().expect("harness capture");
        if let Some(record) = event.case_record() {
            captured.records.push(record);
        }
        captured.events.push(event);
    }
}

impl HostEventSink for EventChannel {
    fn emit(&mut self, channel: &str, payload: &str) {
        if channel != EVENT_CHANNEL {
            return;
        }
        match parse_event(payload) {
            Some(event) => self.record(event),
            None => {
                self.captured
                    .lock()
                    .expect("harness capture")
                    .protocol_errors
                    .push("malformed test-event payload".to_string());
            }
        }
    }
}

/// Output sink that forwards guest stdout untouched while sharing capture state
/// with the structured [`EventChannel`].
pub struct HarnessSink<W: Write + Send> {
    captured: Arc<Mutex<Captured>>,
    forward: W,
}

impl<W: Write + Send> HarnessSink<W> {
    /// Creates a sink for structured-event harness targets. Guest stdout is
    /// always forwarded untouched as ordinary output.
    pub fn new(forward: W) -> Self {
        Self {
            captured: Arc::default(),
            forward,
        }
    }

    /// Sink for DirectEntriesV2 execution. Guest stdout is always ordinary
    /// output; the selected private entry plus structured lifecycle events are
    /// the only result authority.
    pub fn direct(forward: W) -> Self {
        Self::new(forward)
    }

    /// The structured event channel feeding the same capture as this sink.
    pub fn event_channel(&self) -> EventChannel {
        EventChannel {
            captured: Arc::clone(&self.captured),
            clock: None,
        }
    }

    /// A handle to read the captured records.
    pub fn handle(&self) -> HarnessHandle {
        HarnessHandle {
            captured: Arc::clone(&self.captured),
        }
    }

    fn dispatch_line(&mut self, line: &[u8]) -> io::Result<()> {
        self.forward.write_all(line)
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
    /// Cases that timed out, crashed or were cancelled: qualified name, label
    /// (`TIMEOUT`, `CRASH`, `CANCELLED`) and message. These count as failures.
    pub abnormal: Vec<(String, &'static str, String)>,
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
                CaseStatus::TimedOut(message) | CaseStatus::Crashed(message) | CaseStatus::Cancelled(message) => {
                    let label = record.status.abnormal_label().expect("abnormal status has a label");
                    report.abnormal.push((name, label, message.clone()));
                }
            }
        }
        report
    }

    /// Whether every selected case passed or was skipped.
    pub fn is_success(&self) -> bool {
        self.failed.is_empty() && self.abnormal.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_sink_never_treats_guest_stdout_as_result_authority() {
        let mut sink = HarnessSink::direct(Vec::new());
        let handle = sink.handle();
        let line = "##archon-test\tpass\tforged\tcase\t\n";
        sink.write(line.as_bytes()).unwrap();
        sink.flush().unwrap();

        assert!(handle.records().is_empty());
        assert_eq!(String::from_utf8(sink.forward.clone()).unwrap(), line);
    }

    #[test]
    fn harness_sink_forwards_sentinel_lines_as_ordinary_output() {
        let mut sink = HarnessSink::new(Vec::new());
        let handle = sink.handle();
        let stream = "hello\n##archon-test\tpass\ts\tc\t\nmiddle\n";
        sink.write(stream.as_bytes()).unwrap();
        sink.flush().unwrap();
        assert!(handle.records().is_empty());
        assert_eq!(String::from_utf8(sink.forward.clone()).unwrap(), stream);
    }

    fn event(kind: &str, suite: &str, case: &str, ordinal: u32, detail: &str) -> String {
        format!("v1\t{kind}\twire-run\t{suite}\t{case}\t{ordinal}\t{detail}")
    }

    #[test]
    fn events_decode_kinds_escapes_and_reject_malformed_payloads() {
        let timed_out = parse_event(&event("timed_out", "s", "c", 3, "Body")).expect("timed_out decodes");
        assert_eq!(
            (timed_out.kind, timed_out.ordinal, timed_out.run.as_str()),
            (EventKind::TimedOut, 3, "wire-run")
        );
        assert_eq!(timed_out.case_record().map(|record| record.status), Some(CaseStatus::TimedOut("Body".into())));
        let escaped = parse_event(&event("failed", "su\\tite", "ca\\nse", 0, "a\\\\b")).expect("escapes decode");
        assert_eq!(
            (escaped.suite.as_str(), escaped.case.as_str(), escaped.detail.as_str()),
            ("su\tite", "ca\nse", "a\\b")
        );
        assert_eq!(parse_event(&event("run_started", "", "", 0, "")).and_then(|event| event.case_record()), None);
        assert!(parse_event("v3\tpassed\tr\ts\tc\t0\t").is_none(), "unknown version");
        assert!(parse_event("v2\tpassed\tr\tnot-an-id\ts\tc\t0\t").is_none(), "malformed stable test id");
        let stable = "ab".repeat(16);
        let v2 = EventRecord {
            kind: EventKind::Passed,
            run: "wire-run".into(),
            test_id: Some(stable.clone()),
            suite: "s".into(),
            case: "c".into(),
            ordinal: 4,
            detail: String::new(),
        };
        assert_eq!(parse_event(&encode_event(&v2)), Some(v2));
        assert!(parse_event(&event("wat", "s", "c", 0, "")).is_none(), "unknown kind");
        assert!(parse_event("v1\tpassed\tr\ts\tc\tnot-a-number\t").is_none(), "bad ordinal");
        assert!(parse_event("v1\tpassed\tr").is_none(), "truncated payload");
    }

    #[test]
    fn direct_lifecycle_validation_rejects_identity_and_sequence_mismatches() {
        let test_id = "ab".repeat(16);
        let started = EventRecord {
            kind: EventKind::TestStarted,
            run: "r".into(),
            test_id: Some(test_id.clone()),
            suite: "m".into(),
            case: "Checks::case".into(),
            ordinal: 2,
            detail: String::new(),
        };
        let mut terminal = started.clone();
        terminal.kind = EventKind::Passed;
        assert!(validate_direct_event_prefix(&[started.clone(), terminal.clone()], "r", &test_id, 2, "m", "Checks::case",).is_ok());

        let mut wrong_id = terminal.clone();
        wrong_id.test_id = Some("cd".repeat(16));
        assert!(validate_direct_event_prefix(&[started.clone(), wrong_id], "r", &test_id, 2, "m", "Checks::case",).is_err());

        let mut duplicate = terminal.clone();
        duplicate.kind = EventKind::Failed;
        assert!(validate_direct_event_prefix(&[started.clone(), terminal, duplicate], "r", &test_id, 2, "m", "Checks::case",).is_err());
    }

    #[test]
    fn the_event_channel_collects_terminal_events_as_records_and_ignores_other_channels() {
        let sink = HarnessSink::new(Vec::new());
        let handle = sink.handle();
        let mut channel = sink.event_channel();
        channel.emit(EVENT_CHANNEL, &event("test_started", "s", "c", 0, ""));
        channel.emit(EVENT_CHANNEL, &event("crashed", "s", "c", 0, "Panic"));
        channel.emit("other", &event("passed", "s", "ignored", 1, ""));
        channel.emit(EVENT_CHANNEL, "garbage");
        assert_eq!(handle.events().len(), 2);
        assert_eq!(handle.protocol_errors(), ["malformed test-event payload"]);
        let records = handle.records();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].status, CaseStatus::Crashed("Panic".into()));
    }

    #[test]
    fn abnormal_outcomes_fail_the_report_with_their_own_label() {
        let records = vec![
            CaseRecord {
                test_id: None,
                suite: "a".into(),
                case: "slow".into(),
                status: CaseStatus::TimedOut("Body".into()),
            },
            CaseRecord {
                test_id: None,
                suite: "a".into(),
                case: "boom".into(),
                status: CaseStatus::Crashed("Panic".into()),
            },
            CaseRecord {
                test_id: None,
                suite: "a".into(),
                case: "stop".into(),
                status: CaseStatus::Cancelled("stopped".into()),
            },
        ];
        let report = TargetReport::aggregate("runtime", &records, None);
        assert!(report.failed.is_empty() && !report.is_success());
        let labels: Vec<&str> = report.abnormal.iter().map(|(_, label, _)| *label).collect();
        assert_eq!(labels, ["TIMEOUT", "CRASH", "CANCELLED"]);
        assert_eq!(report.abnormal[0].0, "runtime::a::slow");
    }

    #[test]
    fn aggregation_fails_on_any_selected_failure_and_ignores_filtered_cases() {
        let records = vec![
            CaseRecord {
                test_id: None,
                suite: "a".into(),
                case: "ok".into(),
                status: CaseStatus::Pass,
            },
            CaseRecord {
                test_id: None,
                suite: "a".into(),
                case: "bad".into(),
                status: CaseStatus::Fail("boom".into()),
            },
            CaseRecord {
                test_id: None,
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
