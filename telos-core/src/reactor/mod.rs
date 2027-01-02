//! Phase-2 Reactor runtime for asynchronous completion, workers, timers, poller, and executor liveness.
//!
//! # Architecture
//!
//! ```text
//! Reactor
//!  ├── ReactorRegistry (generational token table, GC-roots active targets)
//!  ├── Poller (mio-backed descriptor readiness & cross-thread waker)
//!  ├── WorkerPool (plain-data off-thread execution + cross-thread wake)
//!  ├── TimerQueue (monotonic deadline min-heap, no timer thread)
//!  └── Unified Wait (mio::poll(min(timer, cap)) + non-blocking ingress drain)
//! ```
//!
//! # Law of Confinement (PDR-0016)
//! No `mio` type appears outside `telos-core/src/reactor/`.
//! External layers only interact with reactor tokens and plain results.

pub mod poller;
pub mod registry;
pub mod timer;
pub mod worker;

pub use poller::{PollInterest, PollReadiness, Poller, WAKER_TOKEN};
pub use registry::{ReactorRegistration, ReactorRegistry, ReactorSource, ReactorToken, RegistrationState};
pub use timer::{TimerEntry, TimerQueue};
pub use worker::{DEFAULT_WORKER_THREADS, WorkerCompletion, WorkerCompletionSender, WorkerJob, WorkerOutcome, WorkerPool, WorkerResult};

use crate::heap::ObjRef;
use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

/// A completed reactor event ready to be materialized and delivered to its target on the VM thread.
#[derive(Debug, Clone)]
pub struct ReactorCompletionEvent {
    // The slot may be reused while this event waits for delivery.
    registration_id: i64,
    source: ReactorSource,
    /// The target object handle (e.g. `Future` instance).
    pub target: ObjRef,
    /// Plain-data execution outcome.
    pub outcome: WorkerOutcome,
}

/// One read-only observation of an external wait. Neither the reactor token
/// nor an operation capable of resolving the target crosses into guest code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExternalInterest {
    pub registration_id: i64,
    pub target: ObjRef,
    pub source: ReactorSource,
    pub remaining: Option<Duration>,
}

/// Result of attempting a non-blocking pollable operation under try-first discipline.
#[derive(Debug, PartialEq, Eq)]
pub enum PollOpResult<T> {
    /// The operation succeeded immediately without blocking.
    Ready(T),
    /// The operation would block; caller must register interest on the poller.
    WouldBlock,
    /// An unrecoverable I/O error occurred.
    Err(String),
}

/// Number of dispatch safepoints between nonblocking poller checks while
/// pollable or timer sources are active (`RTO-008`).
const REACTOR_POLL_SAFEPOINT_CADENCE: u16 = 256;

/// The core reactor managing external completions, timers, workers, and descriptor readiness.
pub struct Reactor {
    /// Generational table of live registrations.
    pub registry: ReactorRegistry,
    /// Priority queue of active timers.
    pub timers: TimerQueue,
    /// OS descriptor readiness poller and cross-thread waker.
    pub poller: Poller,
    /// Bounded background worker pool.
    pub worker_pool: WorkerPool,
    completion_tx: WorkerCompletionSender,
    completion_rx: Receiver<WorkerCompletion>,
    ingress_pending: Arc<AtomicUsize>,
    poll_safepoint_countdown: u16,
    pending_worker_completions: VecDeque<WorkerCompletion>,
    pending_poll_events: VecDeque<(ReactorToken, PollReadiness)>,
    undelivered: VecDeque<ReactorCompletionEvent>,
    // Nested settlement may inspect unattempted events in an outer batch.
    // Keep the original iterators so snapshotting never copies payloads.
    deliveries: Vec<std::vec::IntoIter<ReactorCompletionEvent>>,
    next_source: ReactorSource,
    poll_error: Option<io::Error>,
}

impl Default for Reactor {
    fn default() -> Self {
        Self::new(DEFAULT_WORKER_THREADS)
    }
}

impl Reactor {
    /// Creates a new reactor with `worker_threads` background worker threads and OS poller.
    pub fn new(worker_threads: usize) -> Self {
        let poller = Poller::new().expect("Failed to initialize reactor OS poller");
        let (raw_completion_tx, completion_rx) = channel::<WorkerCompletion>();
        let ingress_pending = Arc::new(AtomicUsize::new(0));
        let completion_tx = WorkerCompletionSender::new(raw_completion_tx, Arc::clone(&ingress_pending), Some(poller.waker()));
        let worker_pool = WorkerPool::new(worker_threads, completion_tx.clone());

        Self {
            registry: ReactorRegistry::new(),
            timers: TimerQueue::new(),
            poller,
            worker_pool,
            completion_tx,
            completion_rx,
            ingress_pending,
            poll_safepoint_countdown: REACTOR_POLL_SAFEPOINT_CADENCE,
            pending_worker_completions: VecDeque::new(),
            pending_poll_events: VecDeque::new(),
            undelivered: VecDeque::new(),
            deliveries: Vec::new(),
            next_source: ReactorSource::Timer,
            poll_error: None,
        }
    }

    /// Returns a clone of the completion sender for registering external completion sources.
    pub fn completion_sender(&self) -> WorkerCompletionSender {
        self.completion_tx.clone()
    }

    /// Registers a monotonic timer for `target` that expires after `duration`.
    pub fn register_timer(&mut self, target: ObjRef, duration: Duration) -> ReactorToken {
        self.try_register_timer(target, duration).expect("timer deadline out of range")
    }

    /// Check the deadline before publishing a root or an active interest.
    pub fn try_register_timer(&mut self, target: ObjRef, duration: Duration) -> Option<ReactorToken> {
        let deadline = Instant::now().checked_add(duration)?;
        self.timers.compact(&self.registry);
        let token = self.registry.allocate(target, ReactorSource::Timer);
        self.timers.schedule_at(token, deadline);
        Some(token)
    }

    /// Revoke the unique timer owned by a sleep Future. Refuse ambiguous
    /// targets rather than cancelling another operation on the same object.
    pub fn cancel_timer_for(&mut self, target: ObjRef) -> bool {
        let Some(token) = self.registry.timer_for(target) else { return false };
        let cancelled = self.registry.cancel(token);
        self.timers.compact(&self.registry);
        cancelled
    }

    /// Submits a plain-data worker job for `target`.
    pub fn register_worker_job<F>(&mut self, target: ObjRef, work: F) -> ReactorToken
    where
        F: FnOnce() -> WorkerOutcome + Send + 'static,
    {
        let token = self.registry.allocate(target, ReactorSource::Worker);
        let job = WorkerJob { token, work: Box::new(work) };
        if !self.worker_pool.submit(job) {
            // A disconnected pool has no future wake. Deliver an error on
            // the VM thread instead of leaving an unfulfillable interest.
            self.pending_worker_completions.push_back(WorkerCompletion {
                token,
                outcome: WorkerOutcome::Error("worker pool is closed".to_owned()),
            });
        }
        token
    }

    /// Registers interest on an I/O source for `target` in the OS poller.
    pub fn register_pollable<S: mio::event::Source + ?Sized>(&mut self, source: &mut S, target: ObjRef, interest: PollInterest) -> io::Result<ReactorToken> {
        let token = self.registry.allocate(target, ReactorSource::Pollable);
        if let Err(err) = self.poller.register(source, token, interest) {
            self.registry.cancel(token);
            return Err(err);
        }
        Ok(token)
    }

    /// Re-arms interest on an already registered I/O source.
    pub fn reregister_pollable<S: mio::event::Source + ?Sized>(&mut self, source: &mut S, token: ReactorToken, interest: PollInterest) -> io::Result<()> {
        self.check_pollable(token)?;
        self.poller.reregister(source, token, interest)
    }

    /// Deregisters an I/O source and cancels its reactor token.
    pub fn deregister_pollable<S: mio::event::Source + ?Sized>(&mut self, source: &mut S, token: ReactorToken) -> io::Result<()> {
        self.check_pollable(token)?;
        self.poller.deregister(source)?;
        self.registry.cancel(token);
        Ok(())
    }

    /// Registers a raw Unix file descriptor with the reactor poller.
    #[cfg(unix)]
    pub fn register_pollable_raw_fd(&mut self, fd: std::os::unix::io::RawFd, target: ObjRef, interest: PollInterest) -> io::Result<ReactorToken> {
        let token = self.registry.allocate(target, ReactorSource::Pollable);
        if let Err(err) = self.poller.register_raw_fd(fd, token, interest) {
            self.registry.cancel(token);
            return Err(err);
        }
        Ok(token)
    }

    /// Re-arms interest on a raw Unix file descriptor.
    #[cfg(unix)]
    pub fn reregister_pollable_raw_fd(&mut self, fd: std::os::unix::io::RawFd, token: ReactorToken, interest: PollInterest) -> io::Result<()> {
        self.check_pollable(token)?;
        self.poller.reregister_raw_fd(fd, token, interest)
    }

    /// Deregisters a raw Unix file descriptor and cancels its reactor token.
    #[cfg(unix)]
    pub fn deregister_pollable_raw_fd(&mut self, fd: std::os::unix::io::RawFd, token: ReactorToken) -> io::Result<()> {
        self.check_pollable(token)?;
        self.poller.deregister_raw_fd(fd)?;
        self.registry.cancel(token);
        Ok(())
    }

    fn check_pollable(&self, token: ReactorToken) -> io::Result<()> {
        if self.registry.active_source(token) != Some(ReactorSource::Pollable) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "inactive or foreign pollable registration"));
        }
        Ok(())
    }

    /// Admit at most `max_batch` deliveries across all sources. Unselected
    /// entries stay in their original queues with their active roots intact.
    pub fn drain_completions(&mut self, max_batch: usize) -> Vec<ReactorCompletionEvent> {
        self.try_drain_completions(max_batch).expect("reactor OS poll failed")
    }

    /// Return the unattempted tail of a failed delivery batch to the head
    /// of the queue. Its registrations have already retired, so this queue
    /// now owns the GC roots until the driver takes them again.
    pub fn restore_completions(&mut self, remaining: impl DoubleEndedIterator<Item = ReactorCompletionEvent>) {
        for event in remaining.rev() {
            self.undelivered.push_front(event);
        }
    }

    pub(crate) fn begin_delivery(&mut self, events: Vec<ReactorCompletionEvent>) {
        self.deliveries.push(events.into_iter());
    }

    pub(crate) fn next_delivery(&mut self) -> Option<ReactorCompletionEvent> {
        self.deliveries.last_mut().expect("active reactor delivery").next()
    }

    pub(crate) fn finish_delivery(&mut self) {
        let pending = self.deliveries.pop().expect("active reactor delivery");
        if pending.len() != 0 {
            self.restore_completions(pending);
        }
    }

    /// Observe a single monotonic instant without polling, compacting heaps,
    /// draining worker ingress, moving payloads or calling guest functions.
    pub(crate) fn external_interests(&self) -> Vec<ExternalInterest> {
        let now = Instant::now();
        let deadlines: HashMap<_, _> = if self.registry.has_active_source(ReactorSource::Timer) {
            self.timers.deadlines().collect()
        } else {
            HashMap::new()
        };
        let mut interests = Vec::with_capacity(self.registry.active_count() + self.undelivered.len());
        // Queued poll and worker ingress still own active registrations.
        // Looking them up only here skips stale notifications and duplicates.
        for (token, entry) in self.registry.active_registrations() {
            interests.push(ExternalInterest {
                registration_id: entry.observation_id,
                target: entry.target,
                source: entry.source,
                remaining: match entry.source {
                    ReactorSource::Timer => deadlines.get(&token).map(|deadline| deadline.saturating_duration_since(now)),
                    ReactorSource::Worker | ReactorSource::Pollable => None,
                },
            });
        }
        // These registrations have retired, but their completions still
        // await a guest settlement. The currently dispatched item is absent.
        for event in self.undelivered.iter().chain(self.deliveries.iter().flat_map(|batch| batch.as_slice())) {
            interests.push(ExternalInterest {
                registration_id: event.registration_id,
                target: event.target,
                source: event.source,
                remaining: (event.source == ReactorSource::Timer).then_some(Duration::ZERO),
            });
        }
        interests.sort_unstable_by_key(|entry| entry.registration_id);
        interests
    }

    /// Collect a bounded batch, reporting any failed poll before transferring
    /// ownership of the next completion to the driver.
    pub fn try_drain_completions(&mut self, max_batch: usize) -> io::Result<Vec<ReactorCompletionEvent>> {
        if max_batch == 0 {
            return Ok(Vec::new());
        }
        // A driver may reach this boundary without a dispatch safepoint.
        // A constantly due timer must not starve a readable descriptor.
        if self.should_poll_descriptors() {
            self.poll_descriptors(Duration::ZERO);
        }
        if let Some(error) = self.poll_error.take() {
            return Err(error);
        }
        self.drain_signaled_worker_ingress(max_batch);
        self.timers.compact(&self.registry);
        if self.undelivered.is_empty() && self.pending_poll_events.is_empty() && self.pending_worker_completions.is_empty() && self.timers.is_empty() {
            return Ok(Vec::new());
        }
        let now = Instant::now();
        let mut events = Vec::new();
        events.extend(self.undelivered.drain(..self.undelivered.len().min(max_batch)));
        let mut empty_sources = 0;
        while events.len() < max_batch && empty_sources < 3 {
            let source = self.next_source;
            self.next_source = match source {
                ReactorSource::Timer => ReactorSource::Pollable,
                ReactorSource::Pollable => ReactorSource::Worker,
                ReactorSource::Worker => ReactorSource::Timer,
            };
            let candidate = match source {
                ReactorSource::Timer => self.timers.pop_one_due(now).map(|token| (token, WorkerOutcome::Success(WorkerResult::Unit))),
                ReactorSource::Pollable => self
                    .pending_poll_events
                    .pop_front()
                    .map(|(token, readiness)| (token, WorkerOutcome::Success(WorkerResult::Int(i64::from(readiness.bits()))))),
                ReactorSource::Worker => self
                    .pending_worker_completions
                    .pop_front()
                    .map(|completion| (completion.token, completion.outcome)),
            };
            let Some((token, outcome)) = candidate else {
                empty_sources += 1;
                continue;
            };
            empty_sources = 0;
            if self.registry.active_source(token) == Some(source)
                && let Some((target, registration_id)) = self.registry.complete_with_id(token)
            {
                events.push(ReactorCompletionEvent {
                    registration_id,
                    source,
                    target,
                    outcome,
                });
            }
        }
        Ok(events)
    }

    fn should_poll_descriptors(&self) -> bool {
        self.poll_error.is_none() && self.pending_poll_events.is_empty() && self.registry.has_active_source(ReactorSource::Pollable)
    }

    fn poll_descriptors(&mut self, timeout: Duration) {
        match self.poller.poll(Some(timeout)) {
            Ok(ready) => self.pending_poll_events.extend(ready),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => self.poll_error = Some(err),
        }
    }

    #[inline]
    fn has_cadenced_ingress_sources(&self) -> bool {
        self.registry.has_active_source(ReactorSource::Pollable)
    }

    #[inline]
    fn poll_cadence_due(&mut self) -> bool {
        if !self.has_cadenced_ingress_sources() {
            self.poll_safepoint_countdown = REACTOR_POLL_SAFEPOINT_CADENCE;
            return false;
        }
        if self.poll_safepoint_countdown > 1 {
            self.poll_safepoint_countdown -= 1;
            return false;
        }
        self.poll_safepoint_countdown = REACTOR_POLL_SAFEPOINT_CADENCE;
        true
    }

    /// Each sender publishes to the queue before incrementing the count.
    /// Claim only the credits that fit in the buffer. Racing publications
    /// remain visible without probing an empty channel or guessing overflow.
    fn drain_signaled_worker_ingress(&mut self, max_batch: usize) -> (u64, u64) {
        if !self.pending_worker_completions.is_empty() && !self.registry.has_active_source(ReactorSource::Worker) {
            self.pending_worker_completions.clear();
        }
        let room = max_batch.saturating_sub(self.pending_worker_completions.len());
        let available = self.ingress_pending.load(Ordering::Acquire).min(room);
        let mut drained = 0;
        let mut probes = 0;
        for _ in 0..available {
            probes += 1;
            match self.completion_rx.try_recv() {
                Ok(completion) => {
                    // Cancellation can precede publication by any amount.
                    // Drop potentially large stale payloads at first contact.
                    if self.registry.active_source(completion.token) == Some(ReactorSource::Worker) {
                        self.pending_worker_completions.push_back(completion);
                    }
                    drained += 1;
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        if drained != 0 {
            self.ingress_pending.fetch_sub(drained, Ordering::AcqRel);
        }
        (probes, drained as u64)
    }

    /// Polls cross-thread completion ingress and descriptor readiness from a VM
    /// safepoint. Worker-only workloads perform one cheap atomic signal check and
    /// never probe the channel or OS poller while idle. Pollable sources drive
    /// a bounded nonblocking OS poll cadence; timers are serviced at
    /// scheduler/idle completion-delivery boundaries (`drain_completions`).
    pub fn poll_ingress_safepoint(&mut self, max_batch: usize) {
        let _ = self.poll_ingress_safepoint_counted(max_batch);
    }

    pub fn poll_ingress_safepoint_counted(&mut self, max_batch: usize) -> (u64, u64, u64, u64, u64) {
        let signal_checks = 1u64;
        let cadence_due = self.poll_cadence_due();

        let mut os_polls = 0u64;
        let mut countdown_polls = 0u64;
        if cadence_due {
            countdown_polls = 1;
            if self.should_poll_descriptors() {
                os_polls = 1;
                self.poll_descriptors(Duration::ZERO);
            }
        }

        let (try_recv_probes, drained) = self.drain_signaled_worker_ingress(max_batch);
        (signal_checks, try_recv_probes, os_polls, countdown_polls, drained)
    }

    /// Buffered events keep their registrations until admitted. A late
    /// completion for an already cancelled interest never justifies a wait.
    pub fn has_pending_progress(&self) -> bool {
        self.registry.has_active() || !self.undelivered.is_empty()
    }

    /// Reports whether immediate delivery or stale-ingress cleanup is due.
    pub fn has_ready_work(&mut self) -> bool {
        self.has_pending_progress()
            && (self.has_buffered_work()
                || self
                    .timers
                    .next_live_deadline(&self.registry)
                    .is_some_and(|deadline| deadline <= Instant::now()))
    }

    fn has_buffered_work(&self) -> bool {
        self.poll_error.is_some()
            || !self.undelivered.is_empty()
            || self.ingress_pending.load(Ordering::Acquire) != 0
            || !self.pending_worker_completions.is_empty()
            || !self.pending_poll_events.is_empty()
    }

    /// Returns the number of active reactor registrations.
    pub fn active_count(&self) -> usize {
        self.registry.active_count()
    }

    /// Wait for one signal or a bounded interval. An early wake, interruption
    /// or elapsed cap asks the driver to recheck its progress predicates.
    pub fn try_idle_wait(&mut self) -> io::Result<()> {
        self.try_idle_wait_until(None)
    }

    /// The host cutoff and registration deadlines share the monotonic clock.
    pub fn try_idle_wait_until(&mut self, cutoff: Option<Instant>) -> io::Result<()> {
        if let Some(error) = self.poll_error.take() {
            return Err(error);
        }
        if !self.has_pending_progress() || self.has_buffered_work() {
            return Ok(());
        }
        let deadline = self.timers.next_live_deadline(&self.registry).into_iter().chain(cutoff).min();
        let cap = Duration::from_millis(50);
        let timeout = deadline.map_or(cap, |end| end.saturating_duration_since(Instant::now()).min(cap));
        if !timeout.is_zero() {
            // Worker senders publish their credit before signalling the
            // already registered waker. The next bounded drain consumes it.
            self.poll_descriptors(timeout);
        }
        match self.poll_error.take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Compatibility helper for hosts which treat poll failure as fatal.
    pub fn idle_wait(&mut self) {
        self.try_idle_wait().expect("reactor OS poll failed");
    }

    /// Traces all completion targets for active registrations as GC roots.
    pub fn trace_roots(&self, tracer: &mut dyn FnMut(ObjRef)) {
        self.registry.trace_roots(tracer);
        // VM::deliver_events keeps every target in its delivery batches
        // on the temporary root stack, including the current callback.
        for event in &self.undelivered {
            tracer(event.target);
        }
    }

    /// Cleanly shuts down the reactor, poller, workers, and registrations.
    pub fn shutdown(&mut self) {
        self.registry.shutdown();
        self.timers.clear();
        self.worker_pool.shutdown();
        while self.completion_rx.try_recv().is_ok() {}
        self.ingress_pending.store(0, Ordering::Release);
        self.poll_error = None;
        self.next_source = ReactorSource::Timer;
        self.poll_safepoint_countdown = REACTOR_POLL_SAFEPOINT_CADENCE;
        self.pending_worker_completions.clear();
        self.pending_poll_events.clear();
        self.undelivered.clear();
        // A nested shutdown can discard a tail but must leave its caller's
        // delivery boundary intact for the matching finish_delivery.
        for pending in &mut self.deliveries {
            *pending = Vec::new().into_iter();
        }
    }

    /// Generates diagnostic leak reports for any active registrations that were not completed.
    pub fn leak_report(&self) -> Vec<String> {
        let active = self.registry.active_entries();
        let mut reports = Vec::with_capacity(active.len());
        for (token, source, target) in active {
            reports.push(format!(
                "Unclosed reactor registration token: [slot: {}, gen: {}] source: {:?} target: {:?}",
                token.slot, token.generation, source, target
            ));
        }
        reports
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn external_interests_follow_queued_completions_through_reuse_and_nested_delivery() {
        let mut reactor = Reactor::new(1);
        let first = ObjRef::from_opaque_u64(1);
        let second = ObjRef::from_opaque_u64(2);
        reactor.register_timer(first, Duration::ZERO);
        let old = reactor.register_timer(second, Duration::ZERO);
        let before = reactor.external_interests();
        let batch = reactor.drain_completions(2);
        reactor.begin_delivery(batch);
        assert_eq!(reactor.next_delivery().unwrap().target, first);
        assert_eq!(reactor.external_interests(), before[1..]);

        let replacement = reactor.register_timer(second, Duration::ZERO);
        assert_eq!(replacement.slot, old.slot);
        let both = reactor.external_interests();
        assert_eq!(both.len(), 2);
        assert_eq!(both[0], before[1]);
        assert!(both[1].registration_id > both[0].registration_id);
        let nested = reactor.drain_completions(1);
        reactor.begin_delivery(nested);
        assert_eq!(reactor.next_delivery().unwrap().registration_id, both[1].registration_id);
        reactor.finish_delivery();
        // Simulate an error in the outer callback. The untouched tail moves
        // back to the head of the queue with the original display identity.
        reactor.finish_delivery();
        assert_eq!(reactor.external_interests(), before[1..]);
        assert_eq!(reactor.drain_completions(1)[0].registration_id, before[1].registration_id);
        assert!(reactor.external_interests().is_empty());
    }

    #[test]
    fn external_interests_ignore_stale_timer_nodes_and_late_worker_payloads() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(1);
        let timer = reactor.register_timer(target, Duration::from_secs(60));
        assert!(reactor.registry.cancel(timer));
        let worker = reactor.registry.allocate(target, ReactorSource::Worker);
        assert_eq!(worker.slot, timer.slot);
        reactor.pending_worker_completions.push_back(WorkerCompletion {
            token: worker,
            outcome: WorkerOutcome::Success(WorkerResult::Unit),
        });
        let active = reactor.external_interests();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].source, ReactorSource::Worker);
        assert_eq!(active[0].remaining, None);
        assert!(reactor.registry.cancel(worker));
        assert!(reactor.external_interests().is_empty());
        assert_eq!(reactor.pending_worker_completions.len(), 1);
        assert_eq!(reactor.timers.len(), 1);
    }

    #[test]
    fn test_token_registry_lifecycle_and_stale_drop() {
        let mut registry = ReactorRegistry::new();
        let obj1 = ObjRef::from_opaque_u64(100);
        let obj2 = ObjRef::from_opaque_u64(200);

        let token1 = registry.allocate(obj1, ReactorSource::Timer);
        assert_eq!(token1.slot, 0);
        assert_eq!(token1.generation, 1);
        assert!(registry.is_active(token1));
        assert_eq!(registry.active_count(), 1);
        assert!(registry.has_active_source(ReactorSource::Timer));
        assert!(!registry.has_active_source(ReactorSource::Worker));

        // Completing token1 works
        assert_eq!(registry.complete(token1), Some(obj1));
        assert!(!registry.is_active(token1));
        assert_eq!(registry.active_count(), 0);
        assert!(!registry.has_active_source(ReactorSource::Timer));

        // Double completion is a harmless no-op
        assert_eq!(registry.complete(token1), None);

        // Next allocation reuses slot 0 with incremented generation
        let token2 = registry.allocate(obj2, ReactorSource::Worker);
        assert_eq!(token2.slot, 0);
        assert_eq!(token2.generation, 2);
        assert!(registry.is_active(token2));
        assert_eq!(registry.active_count(), 1);
        assert!(registry.has_active_source(ReactorSource::Worker));

        // Stale token1 cannot complete slot 0
        assert_eq!(registry.complete(token1), None);
        assert!(registry.is_active(token2));

        // Cancelling token2
        assert!(registry.cancel(token2));
        assert!(!registry.is_active(token2));
        assert_eq!(registry.active_count(), 0);
        assert!(!registry.has_active_source(ReactorSource::Worker));
    }

    #[test]
    fn test_registry_gc_root_tracing() {
        let mut registry = ReactorRegistry::new();
        let obj1 = ObjRef::from_opaque_u64(10);
        let obj2 = ObjRef::from_opaque_u64(20);

        let token1 = registry.allocate(obj1, ReactorSource::Timer);
        let token2 = registry.allocate(obj2, ReactorSource::Worker);

        let mut roots = Vec::new();
        registry.trace_roots(&mut |r| roots.push(r));
        assert_eq!(roots, vec![obj1, obj2]);

        // Completing token1 removes obj1 from roots
        registry.complete(token1);
        roots.clear();
        registry.trace_roots(&mut |r| roots.push(r));
        assert_eq!(roots, vec![obj2]);

        // Cancelling token2 removes obj2
        registry.cancel(token2);
        roots.clear();
        registry.trace_roots(&mut |r| roots.push(r));
        assert!(roots.is_empty());
    }

    #[test]
    fn registration_owner_and_source_must_match() {
        let mut reactor = Reactor::new(1);
        let mut foreign = ReactorRegistry::new();
        let target = ObjRef::from_opaque_u64(1);
        let token = reactor.registry.allocate(target, ReactorSource::Worker);
        let other = foreign.allocate(target, ReactorSource::Worker);
        assert_eq!((token.slot, token.generation), (other.slot, other.generation));
        assert!(!reactor.registry.cancel(other));
        assert_eq!(foreign.complete(token), None);

        let timer = reactor.register_timer(ObjRef::from_opaque_u64(2), Duration::from_secs(60));
        for invalid in [other, timer] {
            reactor
                .completion_sender()
                .send(WorkerCompletion {
                    token: invalid,
                    outcome: WorkerOutcome::Success(WorkerResult::Int(1)),
                })
                .unwrap();
        }
        assert!(reactor.drain_completions(2).is_empty());
        assert!(reactor.registry.is_active(token));
        assert!(reactor.registry.is_active(timer));
        assert!(foreign.is_active(other));
    }

    #[test]
    fn failed_poll_and_delivery_preserve_unattempted_events_in_order() {
        let mut reactor = Reactor::new(1);
        let targets: Vec<_> = (1..=3).map(ObjRef::from_opaque_u64).collect();
        for target in &targets {
            reactor.register_timer(*target, Duration::ZERO);
        }
        reactor.poll_error = Some(io::Error::other("test poll failure"));
        assert!(reactor.try_drain_completions(3).is_err());
        assert_eq!(reactor.active_count(), 3);
        let mut batch = reactor.try_drain_completions(3).unwrap().into_iter();
        assert_eq!(batch.next().unwrap().target, targets[0]);
        reactor.restore_completions(batch);
        assert_eq!(reactor.active_count(), 0);
        assert!(reactor.has_pending_progress());
        assert!(reactor.has_ready_work());
        let mut roots = Vec::new();
        reactor.trace_roots(&mut |root| roots.push(root));
        assert_eq!(roots, targets[1..]);
        assert_eq!(reactor.drain_completions(1)[0].target, targets[1]);
        assert_eq!(reactor.drain_completions(1)[0].target, targets[2]);
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn mixed_bursts_share_one_limit_and_keep_the_tail_rooted() {
        let mut reactor = Reactor::new(1);
        let readable = PollReadiness {
            is_readable: true,
            is_writable: false,
            is_read_closed: false,
            is_write_closed: false,
            is_error: false,
        };
        let targets: Vec<_> = (1..=12).map(ObjRef::from_opaque_u64).collect();
        for chunk in targets.chunks_exact(3) {
            reactor.register_timer(chunk[0], Duration::ZERO);
            let poll = reactor.registry.allocate(chunk[1], ReactorSource::Pollable);
            reactor.pending_poll_events.push_back((poll, readable));
            let worker = reactor.registry.allocate(chunk[2], ReactorSource::Worker);
            reactor
                .completion_sender()
                .send(WorkerCompletion {
                    token: worker,
                    outcome: WorkerOutcome::Success(WorkerResult::Unit),
                })
                .unwrap();
        }
        assert!(reactor.drain_completions(0).is_empty());
        assert_eq!(reactor.active_count(), 12);
        for (index, target) in targets.iter().enumerate() {
            assert!(reactor.has_ready_work());
            let batch = reactor.drain_completions(1);
            assert_eq!(batch.len(), 1);
            assert_eq!(batch[0].target, *target);
            let mut roots = Vec::new();
            reactor.trace_roots(&mut |root| roots.push(root));
            assert_eq!(roots, targets[index + 1..]);
        }
        assert!(!reactor.has_ready_work());
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn timer_cancellation_keeps_only_live_deadlines_and_bounds_stale_nodes() {
        let mut reactor = Reactor::new(1);
        let keep = ObjRef::from_opaque_u64(1);
        let transient = ObjRef::from_opaque_u64(2);
        let retained = reactor.register_timer(keep, Duration::from_secs(60));
        let deadline = reactor.timers.peek_deadline();
        reactor.register_timer(transient, Duration::ZERO);
        assert!(reactor.has_ready_work());
        assert!(reactor.cancel_timer_for(transient));
        assert!(!reactor.cancel_timer_for(transient));
        assert!(!reactor.has_ready_work());
        assert_eq!(reactor.timers.peek_deadline(), deadline);
        for _ in 0..4096 {
            reactor.register_timer(transient, Duration::from_secs(600));
            assert!(reactor.cancel_timer_for(transient));
            assert!(reactor.timers.len() <= 34);
        }
        let mut roots = Vec::new();
        reactor.trace_roots(&mut |root| roots.push(root));
        assert_eq!(roots, [keep]);
        assert!(reactor.registry.is_active(retained));
        assert!(reactor.cancel_timer_for(keep));
        assert!(reactor.timers.is_empty());
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn cancelling_a_timer_by_target_requires_a_unique_interest() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(11);
        let first = reactor.register_timer(target, Duration::ZERO);
        let second = reactor.register_timer(target, Duration::ZERO);
        assert!(!reactor.cancel_timer_for(target));
        assert!(reactor.registry.cancel(first));
        assert!(reactor.cancel_timer_for(target));
        assert!(!reactor.registry.is_active(second));
        assert!(reactor.drain_completions(1).is_empty());
    }

    #[test]
    fn an_expired_wait_cutoff_cannot_settle_a_later_timer() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(1);
        assert!(reactor.try_register_timer(target, Duration::MAX).is_none());
        assert!(!reactor.has_pending_progress());
        let token = reactor.register_timer(target, Duration::from_secs(60));
        for _ in 0..3 {
            reactor.try_idle_wait_until(Some(Instant::now())).unwrap();
            assert!(reactor.drain_completions(1).is_empty());
            assert!(reactor.registry.is_active(token));
        }
    }

    #[test]
    fn test_timer_min_heap_ordering_and_tie_breaking() {
        let mut queue = TimerQueue::new();
        let mut registry = ReactorRegistry::new();
        let token1 = registry.allocate(ObjRef::from_opaque_u64(1), ReactorSource::Timer);
        let token2 = registry.allocate(ObjRef::from_opaque_u64(2), ReactorSource::Timer);
        let token3 = registry.allocate(ObjRef::from_opaque_u64(3), ReactorSource::Timer);

        let now = Instant::now();
        queue.schedule_at(token1, now + Duration::from_millis(50));
        queue.schedule_at(token2, now + Duration::from_millis(10));
        queue.schedule_at(token3, now + Duration::from_millis(10));

        assert_eq!(queue.len(), 3);
        // Popping at now yields nothing
        assert!(queue.pop_due(now).is_empty());

        // Popping at now + 20ms yields token2, then token3
        let due = queue.pop_due(now + Duration::from_millis(20));
        assert_eq!(due, vec![token2, token3]);

        // Popping at now + 60ms yields token1
        let due = queue.pop_due(now + Duration::from_millis(60));
        assert_eq!(due, vec![token1]);
        assert!(queue.is_empty());
    }

    #[test]
    #[cfg(unix)]
    fn active_readiness_is_serviced_at_safepoints() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(43);
        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();
        reactor.register_pollable(&mut rx, target, PollInterest::Readable).unwrap();
        tx.write_all(b"ready").unwrap();
        let start = Instant::now();
        let mut events = Vec::new();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.poll_ingress_safepoint(1);
            events = reactor.drain_completions(1);
        }
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, target);
    }

    #[test]
    fn pure_compute_safepoint_avoids_channel_and_os_probes() {
        let mut reactor = Reactor::new(1);
        let (signal_checks, probes, os_polls, countdown_polls, drained) = reactor.poll_ingress_safepoint_counted(8);
        assert_eq!(signal_checks, 1);
        assert_eq!(probes, 0);
        assert_eq!(os_polls, 0);
        assert_eq!(countdown_polls, 0);
        assert_eq!(drained, 0);
    }

    #[test]
    fn worker_only_idle_safepoint_avoids_channel_and_os_probes() {
        let mut reactor = Reactor::new(1);
        let token = reactor.registry.allocate(ObjRef::from_opaque_u64(44), ReactorSource::Worker);

        let (signal_checks, probes, os_polls, countdown_polls, drained) = reactor.poll_ingress_safepoint_counted(8);
        assert_eq!(signal_checks, 1);
        assert_eq!(probes, 0);
        assert_eq!(os_polls, 0);
        assert_eq!(countdown_polls, 0);
        assert_eq!(drained, 0);

        assert!(reactor.registry.cancel(token));
    }

    #[test]
    #[cfg(unix)]
    fn pollable_ingress_uses_bounded_safepoint_cadence() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(45);
        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();
        reactor.register_pollable(&mut rx, target, PollInterest::Readable).unwrap();
        tx.write_all(b"ready").unwrap();

        for _ in 1..REACTOR_POLL_SAFEPOINT_CADENCE {
            let (_, probes, os_polls, countdown_polls, drained) = reactor.poll_ingress_safepoint_counted(1);
            assert_eq!(probes, 0);
            assert_eq!(os_polls, 0);
            assert_eq!(countdown_polls, 0);
            assert_eq!(drained, 0);
            assert!(reactor.pending_poll_events.is_empty());
        }

        let (_, probes, os_polls, countdown_polls, drained) = reactor.poll_ingress_safepoint_counted(1);
        assert_eq!(probes, 0);
        assert_eq!(os_polls, 1);
        assert_eq!(countdown_polls, 1);
        assert_eq!(drained, 0);
        assert!(!reactor.pending_poll_events.is_empty());

        let events = reactor.drain_completions(1);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, target);
    }

    #[test]
    fn timer_only_safepoint_avoids_cadence_and_delivers_at_scheduler_boundary() {
        let mut reactor = Reactor::new(1);
        let target = ObjRef::from_opaque_u64(46);
        let _token = reactor.register_timer(target, Duration::from_millis(1));
        std::thread::sleep(Duration::from_millis(5));

        for _ in 0..(REACTOR_POLL_SAFEPOINT_CADENCE * 4) {
            let (signal_checks, probes, os_polls, countdown_polls, drained) = reactor.poll_ingress_safepoint_counted(1);
            assert_eq!(signal_checks, 1);
            assert_eq!(probes, 0);
            assert_eq!(os_polls, 0);
            assert_eq!(countdown_polls, 0);
            assert_eq!(drained, 0);
        }

        let events = reactor.drain_completions(8);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, target);
    }

    #[test]
    fn worker_ingress_signal_race_does_not_lose_completions() {
        const COMPLETIONS: usize = 4096;
        let mut reactor = Reactor::new(1);
        let sender = reactor.completion_sender();
        let tokens: Vec<_> = (0..COMPLETIONS)
            .map(|index| reactor.registry.allocate(ObjRef::from_opaque_u64(10_000 + index as u64), ReactorSource::Worker))
            .collect();

        let producer = std::thread::spawn(move || {
            for (index, token) in tokens.into_iter().enumerate() {
                sender
                    .send(WorkerCompletion {
                        token,
                        outcome: WorkerOutcome::Success(WorkerResult::Int(index as i64)),
                    })
                    .unwrap();
                if index % 17 == 0 {
                    std::thread::yield_now();
                }
            }
        });

        let deadline = Instant::now() + Duration::from_secs(5);
        let mut completed = 0usize;
        while completed < COMPLETIONS && Instant::now() < deadline {
            reactor.poll_ingress_safepoint(64);
            completed += reactor.drain_completions(64).len();
            std::thread::yield_now();
        }
        producer.join().unwrap();

        let drain_deadline = Instant::now() + Duration::from_secs(2);
        while completed < COMPLETIONS && Instant::now() < drain_deadline {
            reactor.poll_ingress_safepoint(64);
            completed += reactor.drain_completions(64).len();
        }

        assert_eq!(completed, COMPLETIONS);
        assert_eq!(reactor.active_count(), 0);
        assert_eq!(reactor.ingress_pending.load(Ordering::Acquire), 0);
    }

    #[test]
    fn idle_safepoint_still_drains_cancelled_worker_ingress() {
        let mut reactor = Reactor::new(1);
        let token = reactor.registry.allocate(ObjRef::from_opaque_u64(42), ReactorSource::Worker);
        reactor.registry.cancel(token);
        assert_eq!(reactor.active_count(), 0);
        reactor
            .completion_sender()
            .send(WorkerCompletion {
                token,
                outcome: WorkerOutcome::Success(WorkerResult::Int(7)),
            })
            .unwrap();
        reactor.poll_ingress_safepoint(1);
        assert!(reactor.pending_worker_completions.is_empty(), "cancelled payload should be dropped on ingress");
        assert!(reactor.drain_completions(1).is_empty(), "cancelled completion must remain stale");
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn disconnected_pool_cannot_strand_a_worker_interest() {
        let mut reactor = Reactor::new(1);
        reactor.worker_pool.shutdown();
        let target = ObjRef::from_opaque_u64(50);
        reactor.register_worker_job(target, || WorkerOutcome::Success(WorkerResult::Unit));
        assert!(reactor.has_ready_work());
        let batch = reactor.drain_completions(1);
        assert_eq!(batch[0].target, target);
        assert!(matches!(batch[0].outcome, WorkerOutcome::Error(_)));
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn test_worker_job_round_trip() {
        let mut reactor = Reactor::new(2);
        let obj = ObjRef::from_opaque_u64(42);

        let _token = reactor.register_worker_job(obj, || WorkerOutcome::Success(WorkerResult::Int(12345)));

        assert!(reactor.has_pending_progress());

        // Wait for worker to finish
        let start = Instant::now();
        let mut events = Vec::new();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.idle_wait();
            events = reactor.drain_completions(16);
        }

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, obj);
        assert_eq!(events[0].outcome, WorkerOutcome::Success(WorkerResult::Int(12345)));
        assert!(!reactor.has_pending_progress());
    }

    #[test]
    fn test_waker_cross_thread_wake() {
        let mut reactor = Reactor::new(1);
        let obj = ObjRef::from_opaque_u64(88);

        // Submit a worker job that sleeps briefly before completing
        let _token = reactor.register_worker_job(obj, || {
            std::thread::sleep(Duration::from_millis(20));
            WorkerOutcome::Success(WorkerResult::String("woken".to_string()))
        });

        // idle_wait should be unblocked by Waker::wake() promptly without hitting a 50ms cap
        let start = Instant::now();
        let mut events = Vec::new();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.idle_wait();
            events = reactor.drain_completions(16);
        }

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, obj);
        assert_eq!(events[0].outcome, WorkerOutcome::Success(WorkerResult::String("woken".to_string())));
    }

    #[test]
    #[cfg(unix)]
    fn test_stale_poll_readiness_discard() {
        let mut reactor = Reactor::new(1);
        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();
        let token = reactor
            .register_pollable(&mut rx, ObjRef::from_opaque_u64(101), PollInterest::Readable)
            .unwrap();
        tx.write_all(b"old").unwrap();
        reactor.try_idle_wait().unwrap();
        assert_eq!(reactor.pending_poll_events.front().unwrap().0, token);

        reactor.deregister_pollable(&mut rx, token).unwrap();
        let replacement = reactor.register_timer(ObjRef::from_opaque_u64(102), Duration::from_secs(60));
        assert_eq!(token.slot, replacement.slot);
        assert_ne!(token.generation, replacement.generation);
        assert!(reactor.drain_completions(16).is_empty());
        assert!(reactor.registry.is_active(replacement));
        assert!(reactor.registry.cancel(replacement));
    }

    #[test]
    #[cfg(unix)]
    fn duplicate_readiness_does_not_consume_a_new_descriptor() {
        let mut reactor = Reactor::new(1);
        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();
        let original = reactor.register_pollable(&mut rx, ObjRef::from_opaque_u64(1), PollInterest::Readable).unwrap();
        tx.write_all(b"x").unwrap();
        reactor.try_idle_wait().unwrap();
        let edge = *reactor.pending_poll_events.front().unwrap();
        reactor.pending_poll_events.push_back(edge);
        assert_eq!(reactor.drain_completions(1).len(), 1);
        let (mut tx2, mut rx2) = mio::unix::pipe::new().unwrap();
        let target = ObjRef::from_opaque_u64(2);
        let next = reactor.register_pollable(&mut rx2, target, PollInterest::Readable).unwrap();
        assert_eq!(original.slot, next.slot);
        assert!(reactor.deregister_pollable(&mut rx2, original).is_err());
        assert!(reactor.drain_completions(1).is_empty());
        assert!(reactor.registry.is_active(next));
        tx2.write_all(b"y").unwrap();
        reactor.try_idle_wait().unwrap();
        assert_eq!(reactor.drain_completions(1)[0].target, target);
    }

    #[test]
    #[cfg(unix)]
    fn test_unified_wait_timer_and_worker_and_poll() {
        let mut reactor = Reactor::new(2);
        let obj_timer = ObjRef::from_opaque_u64(1);
        let obj_worker = ObjRef::from_opaque_u64(2);
        let obj_pipe = ObjRef::from_opaque_u64(3);

        // 1. Timer scheduled for 25ms
        let _t_token = reactor.register_timer(obj_timer, Duration::from_millis(25));

        // 2. Worker scheduled to complete in 15ms
        let _w_token = reactor.register_worker_job(obj_worker, || {
            std::thread::sleep(Duration::from_millis(15));
            WorkerOutcome::Success(WorkerResult::Int(999))
        });

        // 3. Pipe setup
        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();
        let _s_token = reactor.register_pollable(&mut rx, obj_pipe, PollInterest::Readable).unwrap();

        // Write to pipe to trigger readiness
        tx.write_all(b"x").unwrap();

        let mut collected = Vec::new();
        let start = Instant::now();
        while collected.len() < 3 && start.elapsed() < Duration::from_secs(3) {
            reactor.idle_wait();
            let batch = reactor.drain_completions(16);
            collected.extend(batch);
        }

        assert_eq!(collected.len(), 3);
        let targets: Vec<ObjRef> = collected.iter().map(|e| e.target).collect();
        assert!(targets.contains(&obj_timer));
        assert!(targets.contains(&obj_worker));
        assert!(targets.contains(&obj_pipe));
    }

    #[test]
    #[cfg(unix)]
    fn test_loopback_try_first_and_readiness_and_buffered_data() {
        let mut reactor = Reactor::new(1);
        let obj_read = ObjRef::from_opaque_u64(500);

        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();

        // Sender writes data BEFORE receiver registers poller interest
        tx.write_all(b"hello telos").unwrap();

        // Try-first discipline:
        // Try non-blocking read immediately
        let mut buf = [0u8; 32];
        match rx.read(&mut buf) {
            Ok(n) => {
                // Successfully read buffered data directly without deadlocking on edge-triggered poller!
                assert_eq!(&buf[..n], b"hello telos");
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                panic!("Expected data already in kernel buffer to succeed on try-first!");
            }
            Err(e) => panic!("Unexpected I/O error: {:?}", e),
        }

        // Now buffer is empty. A second read will return WouldBlock
        match rx.read(&mut buf) {
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // Correct! Now register interest with reactor poller
                let _token = reactor.register_pollable(&mut rx, obj_read, PollInterest::Readable).unwrap();

                // Send more data from sender to trigger readiness edge
                tx.write_all(b"second message").unwrap();

                let mut events = Vec::new();
                let start = Instant::now();
                while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
                    reactor.idle_wait();
                    events = reactor.drain_completions(16);
                }

                assert_eq!(events.len(), 1);
                assert_eq!(events[0].target, obj_read);

                // Drain the second message
                let n2 = rx.read(&mut buf).unwrap();
                assert_eq!(&buf[..n2], b"second message");
            }
            res => panic!("Expected WouldBlock on empty stream, got {:?}", res),
        }
    }

    #[test]
    #[cfg(unix)]
    fn test_rearm_correctness_and_partial_drain() {
        let mut reactor = Reactor::new(1);
        let obj1 = ObjRef::from_opaque_u64(601);
        let obj2 = ObjRef::from_opaque_u64(602);

        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();

        let token1 = reactor.register_pollable(&mut rx, obj1, PollInterest::Readable).unwrap();

        tx.write_all(b"packet 1 and packet 2").unwrap();

        let mut events = Vec::new();
        let start = Instant::now();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.idle_wait();
            events = reactor.drain_completions(16);
        }

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, obj1);

        // Read only "packet 1 " (partial drain)
        let mut buf = [0u8; 9];
        let n = rx.read(&mut buf).unwrap();
        assert_eq!(&buf[..n], b"packet 1 ");

        // Re-arm poller with fresh token for obj2
        let token2 = reactor.registry.allocate(obj2, ReactorSource::Pollable);
        reactor.poller.reregister(&mut rx, token2, PollInterest::Readable).unwrap();

        // Write more data to create a new edge
        tx.write_all(b" and packet 3").unwrap();

        events.clear();
        let start = Instant::now();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.idle_wait();
            events = reactor.drain_completions(16);
        }

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, obj2);

        // Drain rest of pipe
        let mut rem_buf = [0u8; 64];
        let n_rem = rx.read(&mut rem_buf).unwrap();
        assert_eq!(&rem_buf[..n_rem], b"and packet 2 and packet 3");
    }

    #[test]
    #[cfg(unix)]
    fn test_read_write_interests_independent() {
        let mut reactor = Reactor::new(1);
        let obj_r = ObjRef::from_opaque_u64(701);
        let obj_w = ObjRef::from_opaque_u64(702);

        let (mut tx, mut rx) = mio::unix::pipe::new().unwrap();

        let _token_r = reactor.register_pollable(&mut rx, obj_r, PollInterest::Readable).unwrap();
        let _token_w = reactor.register_pollable(&mut tx, obj_w, PollInterest::Writable).unwrap();

        // tx is immediately writable
        let mut events = Vec::new();
        let start = Instant::now();
        while events.is_empty() && start.elapsed() < Duration::from_secs(2) {
            reactor.idle_wait();
            events = reactor.drain_completions(16);
        }

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target, obj_w);
        if let WorkerOutcome::Success(WorkerResult::Int(bits)) = events[0].outcome {
            assert_ne!(bits & (1 << 1), 0, "Expected writable bit set");
        } else {
            panic!("Expected WorkerResult::Int outcome for poller readiness");
        }
    }

    #[test]
    #[cfg(unix)]
    fn test_descriptor_gc_root_retention_and_release() {
        let mut reactor = Reactor::new(1);
        let obj = ObjRef::from_opaque_u64(801);

        let (_tx, mut rx) = mio::unix::pipe::new().unwrap();

        let token = reactor.register_pollable(&mut rx, obj, PollInterest::Readable).unwrap();

        // Target should be rooted while registration is active
        let mut roots = Vec::new();
        reactor.trace_roots(&mut |r| roots.push(r));
        assert_eq!(roots, vec![obj]);

        // Deregistering releases the root
        reactor.deregister_pollable(&mut rx, token).unwrap();
        roots.clear();
        reactor.trace_roots(&mut |r| roots.push(r));
        assert!(roots.is_empty());
    }

    #[test]
    fn test_empty_reactor_clean_exit() {
        let mut reactor = Reactor::new(1);
        assert!(!reactor.has_pending_progress());
        assert_eq!(reactor.active_count(), 0);

        // idle_wait on empty reactor returns immediately without blocking
        reactor.idle_wait();
        let completions = reactor.drain_completions(16);
        assert!(completions.is_empty());
        assert!(reactor.leak_report().is_empty());
    }

    #[test]
    fn test_shutdown_and_leak_reporting() {
        let mut reactor = Reactor::new(1);
        let obj = ObjRef::from_opaque_u64(99);

        let token = reactor.register_timer(obj, Duration::from_secs(60));
        assert_eq!(reactor.active_count(), 1);

        let leaks = reactor.leak_report();
        assert_eq!(leaks.len(), 1);
        assert!(leaks[0].contains("slot: 0"));

        reactor.shutdown();
        assert_eq!(reactor.active_count(), 0);
        assert!(!reactor.registry.is_active(token));
        assert!(reactor.leak_report().is_empty());
    }

    #[test]
    fn test_confinement_no_mio_outside_reactor() {
        // Assert at test time that no files in the workspace (outside telos-core/src/reactor) use `mio::`
        let core_src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in walkdir(core_src_dir.as_path()) {
            let path_str = entry.to_string_lossy();
            if path_str.ends_with(".rs") && !path_str.contains("/reactor/") && !path_str.ends_with("/reactor.rs") {
                let content = std::fs::read_to_string(&entry).unwrap();
                assert!(
                    !content.contains("mio::"),
                    "Found prohibited mio usage outside reactor module in file: {}",
                    path_str
                );
            }
        }
    }

    fn walkdir(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut files = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    files.extend(walkdir(&path));
                } else {
                    files.push(path);
                }
            }
        }
        files
    }
}
