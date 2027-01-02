//! Monotonic timer queue and deadline management.
//!
//! Timers are stored in a min-heap ordered by monotonic deadline and insertion
//! sequence, driven directly by the VM executor's safepoint ingress and idle-wait
//! loop without requiring a dedicated timer thread.

use super::registry::{ReactorRegistry, ReactorSource, ReactorToken};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

/// A single scheduled timer entry in the priority queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerEntry {
    /// Monotonic deadline at which this timer expires.
    pub deadline: Instant,
    /// Monotonic sequence number ensuring deterministic tie-breaking for equal deadlines.
    pub sequence: u64,
    /// Reactor registration token to complete on expiration.
    pub token: ReactorToken,
}

impl Ord for TimerEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap in Rust, so reverse the comparison for a min-heap:
        // Earlier deadline comes first (greater priority).
        other.deadline.cmp(&self.deadline).then_with(|| other.sequence.cmp(&self.sequence))
    }
}

impl PartialOrd for TimerEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Min-heap of active monotonic timers.
#[derive(Debug, Default)]
pub struct TimerQueue {
    heap: BinaryHeap<TimerEntry>,
    next_sequence: u64,
}

impl TimerQueue {
    /// Creates an empty timer queue.
    pub fn new() -> Self {
        Self {
            heap: BinaryHeap::new(),
            next_sequence: 0,
        }
    }

    /// Schedules a timer to expire after `duration` from `Instant::now()`.
    pub fn schedule(&mut self, token: ReactorToken, duration: Duration) {
        let deadline = Instant::now().checked_add(duration).expect("timer deadline out of range");
        self.schedule_at(token, deadline);
    }

    /// Enqueues an already validated deadline from this monotonic clock.
    pub(super) fn schedule_at(&mut self, token: ReactorToken, deadline: Instant) {
        if self.next_sequence == u64::MAX {
            // Sequence only orders live ties. Renumber in insertion order
            // before wrapping would put the newest entry ahead of older ones.
            let mut entries = std::mem::take(&mut self.heap).into_vec();
            entries.sort_unstable_by_key(|entry| entry.sequence);
            for (sequence, entry) in entries.iter_mut().enumerate() {
                entry.sequence = sequence as u64;
            }
            self.next_sequence = entries.len() as u64;
            self.heap = BinaryHeap::from(entries);
        }
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.heap.push(TimerEntry { deadline, sequence, token });
    }

    /// Stale nodes contain only identities. Keep at most one such node per
    /// live timer plus a small allowance to amortize heap reconstruction.
    pub(super) fn compact(&mut self, registry: &ReactorRegistry) {
        let live = registry.count_source(ReactorSource::Timer);
        if live == 0 {
            self.clear();
        } else if self.heap.len() > live.saturating_mul(2).saturating_add(32) {
            self.heap.retain(|entry| registry.active_source(entry.token) == Some(ReactorSource::Timer));
        }
    }

    /// Remove cancelled heads before using any deadline to choose a wait.
    pub(super) fn next_live_deadline(&mut self, registry: &ReactorRegistry) -> Option<Instant> {
        self.compact(registry);
        while let Some(entry) = self.heap.peek() {
            if registry.active_source(entry.token) == Some(ReactorSource::Timer) {
                return Some(entry.deadline);
            }
            self.heap.pop();
        }
        None
    }

    /// Returns the monotonic deadline of the earliest scheduled timer, if any.
    pub fn peek_deadline(&self) -> Option<Instant> {
        self.heap.peek().map(|entry| entry.deadline)
    }

    /// Read-only deadline index for one snapshot. Callers match the entire
    /// generation-tagged token against active registrations.
    pub(super) fn deadlines(&self) -> impl Iterator<Item = (ReactorToken, Instant)> + '_ {
        self.heap.iter().map(|entry| (entry.token, entry.deadline))
    }

    /// Pops and returns all timer tokens whose deadline has passed by `now`.
    pub fn pop_due(&mut self, now: Instant) -> Vec<ReactorToken> {
        std::iter::from_fn(|| self.pop_one_due(now)).collect()
    }

    pub(super) fn pop_one_due(&mut self, now: Instant) -> Option<ReactorToken> {
        if self.heap.peek()?.deadline > now {
            return None;
        }
        self.heap.pop().map(|entry| entry.token)
    }

    /// Returns the number of scheduled timers in the queue.
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Returns `true` if no timers are scheduled.
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Clears all timers from the queue.
    pub fn clear(&mut self) {
        self.heap.clear();
        self.next_sequence = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::ObjRef;

    #[test]
    fn equal_deadlines_keep_insertion_order_across_sequence_rollover() {
        let mut registry = ReactorRegistry::new();
        let mut queue = TimerQueue::new();
        let now = Instant::now();
        let tick = Duration::from_nanos(1);
        let deadline = now + tick;
        let tokens: Vec<_> = (1..=3).map(|id| registry.allocate(ObjRef::from_opaque_u64(id), ReactorSource::Timer)).collect();
        queue.next_sequence = u64::MAX - 1;
        for token in &tokens {
            queue.schedule_at(*token, deadline);
        }
        assert_eq!(queue.pop_one_due(now), None);
        assert_eq!(queue.pop_one_due(deadline), Some(tokens[0]));
        assert_eq!(queue.pop_due(deadline + tick), tokens[1..]);
        assert!(queue.is_empty());
    }
}
