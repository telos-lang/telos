//! Supervision of one runtime test target: per-case timeouts and crash detection.
//!
//! The VM can only be stopped as a whole, so a case that hangs or kills the VM ends
//! the run. The structured event channel tells Archon which case was in flight
//! (a `test_started` event with no terminal event). Archon then records that case as
//! `timed_out` or `crashed`, excludes it and every case already finished, and starts
//! the target again so the remaining cases still run.

use crate::harness::{EventKind, EventRecord};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use telos_core::error::VmDriveError;
use telos_core::vm::execution_control::ExecutionCancellation;

/// Phase label reported for timeouts. Archon cannot see inside a case, so every
/// timeout is attributed to the body, matching `TestPhase::Body.label` in testkit.
pub const TIMEOUT_PHASE: &str = "body";

/// Tracks when the case currently executing started.
#[derive(Clone, Default)]
pub struct CaseClock {
    started: Arc<Mutex<Option<Instant>>>,
}

impl CaseClock {
    /// Marks a case as started now.
    pub fn start(&self) {
        *self.started.lock().expect("case clock") = Some(Instant::now());
    }

    /// Marks that no case is executing.
    pub fn clear(&self) {
        *self.started.lock().expect("case clock") = None;
    }

    /// How long the current case has been running, if one is.
    pub fn elapsed(&self) -> Option<Duration> {
        self.started.lock().expect("case clock").map(|started| started.elapsed())
    }
}

/// Background thread that cancels the VM when one case exceeds its time budget.
pub struct Watchdog {
    stop: Arc<AtomicBool>,
    timed_out: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl Watchdog {
    /// Starts watching `clock`; once a case runs longer than `timeout`, `cancellation`
    /// is signaled and the watchdog exits.
    pub fn spawn(clock: CaseClock, cancellation: ExecutionCancellation, timeout: Duration) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let timed_out = Arc::new(AtomicBool::new(false));
        let (stop_flag, timeout_flag) = (Arc::clone(&stop), Arc::clone(&timed_out));
        let poll = (timeout / 20).clamp(Duration::from_millis(1), Duration::from_millis(20));
        let join = std::thread::spawn(move || {
            while !stop_flag.load(Ordering::Acquire) {
                if clock.elapsed().is_some_and(|elapsed| elapsed >= timeout) {
                    timeout_flag.store(true, Ordering::Release);
                    cancellation.cancel();
                    return;
                }
                std::thread::sleep(poll);
            }
        });
        Self {
            stop,
            timed_out,
            join: Some(join),
        }
    }

    /// Stops the watchdog and reports whether it cancelled the VM for a timeout.
    pub fn finish(mut self) -> bool {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        self.timed_out.load(Ordering::Acquire)
    }
}

/// Why a program run ended abnormally, as far as supervision can tell.
pub enum RunFailure {
    /// The VM stopped the drive with this error.
    Drive(VmDriveError),
    /// The host process panicked while running the VM.
    Panic(String),
}

/// The in-flight case of a run: the last `test_started` event without a terminal event.
pub fn in_flight(events: &[EventRecord]) -> Option<&EventRecord> {
    let mut current = None;
    for event in events {
        match event.kind {
            EventKind::TestStarted => current = Some(event),
            EventKind::Passed | EventKind::Failed | EventKind::Skipped | EventKind::TimedOut | EventKind::Crashed | EventKind::Cancelled => current = None,
            EventKind::RunStarted | EventKind::RunFinished => {}
        }
    }
    current
}

/// The terminal event Archon records for `started` because the run ended abnormally.
///
/// `timed_out` is true when the watchdog cancelled the VM; it takes precedence.
pub fn terminal_for(started: &EventRecord, timed_out: bool, timeout: Option<Duration>, failure: &RunFailure) -> EventRecord {
    let (kind, detail) = if timed_out {
        let budget = timeout.map(|limit| format!(" after {}s", limit.as_secs_f64())).unwrap_or_default();
        (EventKind::TimedOut, format!("{TIMEOUT_PHASE}{budget}"))
    } else {
        match failure {
            RunFailure::Drive(VmDriveError::Resource(telos_core::error::VmResourceTermination::Cancelled)) => {
                (EventKind::Cancelled, "cancelled by host".to_string())
            }
            RunFailure::Drive(VmDriveError::Resource(other)) => (EventKind::Crashed, format!("host-failure: {other}")),
            RunFailure::Drive(VmDriveError::Fatal(fault)) => (EventKind::Crashed, format!("abort: {fault}")),
            RunFailure::Drive(VmDriveError::Guest(error)) => (EventKind::Crashed, format!("panic: {error:?}")),
            RunFailure::Panic(message) => (EventKind::Crashed, format!("panic: {message}")),
        }
    };
    EventRecord {
        kind,
        run: started.run.clone(),
        test_id: started.test_id.clone(),
        suite: started.suite.clone(),
        case: started.case.clone(),
        ordinal: started.ordinal,
        detail,
    }
}

/// Encodes `names` (`suite::case`) for `ARCHON_TEST_EXCLUDE`: newline-delimited with a
/// leading and trailing newline, so the runtime can test membership with one `contains`.
pub fn encode_exclude(names: &[String]) -> String {
    if names.is_empty() {
        return String::new();
    }
    format!("\n{}\n", names.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(kind: EventKind, case: &str, ordinal: u64) -> EventRecord {
        EventRecord {
            kind,
            run: "r".into(),
            test_id: None,
            suite: "s".into(),
            case: case.into(),
            ordinal,
            detail: String::new(),
        }
    }

    #[test]
    fn in_flight_is_the_last_started_case_without_a_terminal_event() {
        let events = vec![
            event(EventKind::RunStarted, "", 0),
            event(EventKind::TestStarted, "a", 0),
            event(EventKind::Passed, "a", 0),
            event(EventKind::TestStarted, "b", 1),
        ];
        assert_eq!(in_flight(&events).map(|event| event.case.as_str()), Some("b"));
        let finished = vec![
            event(EventKind::TestStarted, "a", 0),
            event(EventKind::Failed, "a", 0),
            event(EventKind::RunFinished, "", 0),
        ];
        assert!(in_flight(&finished).is_none());
    }

    #[test]
    fn terminal_kinds_follow_the_failure() {
        let started = event(EventKind::TestStarted, "b", 1);
        let timeout = Some(Duration::from_secs(2));
        let slow = terminal_for(&started, true, timeout, &RunFailure::Panic("ignored".into()));
        assert_eq!((slow.kind, slow.detail.as_str()), (EventKind::TimedOut, "body after 2s"));
        let panic = terminal_for(&started, false, timeout, &RunFailure::Panic("boom".into()));
        assert_eq!((panic.kind, panic.detail.as_str()), (EventKind::Crashed, "panic: boom"));
        let cancelled = terminal_for(
            &started,
            false,
            timeout,
            &RunFailure::Drive(VmDriveError::Resource(telos_core::error::VmResourceTermination::Cancelled)),
        );
        assert_eq!(cancelled.kind, EventKind::Cancelled);
        let budget = terminal_for(
            &started,
            false,
            timeout,
            &RunFailure::Drive(VmDriveError::Resource(telos_core::error::VmResourceTermination::DeadlineExceeded)),
        );
        assert_eq!(budget.kind, EventKind::Crashed);
        assert_eq!((slow.suite.as_str(), slow.case.as_str(), slow.ordinal), ("s", "b", 1));
    }

    #[test]
    fn exclude_encoding_brackets_names_with_newlines() {
        assert_eq!(encode_exclude(&[]), "");
        assert_eq!(encode_exclude(&["s::a".into(), "s::b".into()]), "\ns::a\ns::b\n");
    }

    #[test]
    fn the_watchdog_cancels_only_after_a_case_overruns() {
        let clock = CaseClock::default();
        let cancellation = ExecutionCancellation::new();
        let watchdog = Watchdog::spawn(clock.clone(), cancellation.clone(), Duration::from_millis(40));
        std::thread::sleep(Duration::from_millis(80));
        assert!(!cancellation.is_cancelled(), "no case is running, so nothing times out");
        clock.start();
        std::thread::sleep(Duration::from_millis(200));
        assert!(cancellation.is_cancelled());
        assert!(watchdog.finish());
    }

    #[test]
    fn a_finished_case_never_times_out() {
        let clock = CaseClock::default();
        let cancellation = ExecutionCancellation::new();
        let watchdog = Watchdog::spawn(clock.clone(), cancellation.clone(), Duration::from_millis(100));
        clock.start();
        clock.clear();
        std::thread::sleep(Duration::from_millis(200));
        assert!(!watchdog.finish());
        assert!(!cancellation.is_cancelled());
    }
}
