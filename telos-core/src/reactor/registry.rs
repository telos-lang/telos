//! Reactor token registry and generational registration tracking.
//!
//! Maps generational [`ReactorToken`]s to Telos completion targets ([`ObjRef`]),
//! ensuring O(1) lookups, generation-checked invalidation/stale completion drops,
//! and accurate GC root tracking while registrations are active.

use crate::heap::ObjRef;
use std::collections::{HashMap, hash_map::Entry};
use std::sync::atomic::{AtomicU64, Ordering};

// A poller carries both fields through a pointer-sized OS token. Retire a
// slot before another issuance would alias a prior generation on this host.
pub(super) const TOKEN_FIELD_BITS: u32 = usize::BITS / 2;
pub(super) const MAX_GENERATION: u32 = ((1usize << TOKEN_FIELD_BITS) - 1) as u32;
static NEXT_REGISTRY: AtomicU64 = AtomicU64::new(1);

/// A generation-tagged token representing an active or completed reactor registration.
///
/// Distinct from Fiber park generations and scheduler admission identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReactorToken {
    /// Issuing registry. A slot/generation pair is only unique within it.
    pub(super) owner: u64,
    /// Slot index in the registry.
    pub slot: u32,
    /// Generation of the slot at allocation time.
    pub generation: u32,
}

/// The origin/kind of an asynchronous reactor registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactorSource {
    /// Monotonic timer registration.
    Timer,
    /// Background worker pool computation or I/O.
    Worker,
    /// Pollable OS descriptor readiness (mio-backed).
    Pollable,
}

/// Lifecycle state of a reactor registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationState {
    /// Registration is live and awaiting completion. Its target is GC-rooted.
    Active,
    /// Registration has been completed.
    Completed,
    /// Registration was cancelled or invalidated.
    Cancelled,
}

/// An entry in the reactor registration table.
#[derive(Clone, Debug)]
pub struct ReactorRegistration {
    /// Stable diagnostic identity, independent of slot reuse and poll tokens.
    pub(super) observation_id: i64,
    pub generation: u32,
    pub state: RegistrationState,
    pub target: ObjRef,
    pub source: ReactorSource,
}

/// Generational table of reactor registrations.
#[derive(Debug)]
pub struct ReactorRegistry {
    owner: u64,
    last_observation_id: i64,
    entries: Vec<Option<ReactorRegistration>>,
    free_slots: Vec<u32>,
    active_count: usize,
    active_by_source: [usize; 3],
    // A sleep creates a fresh Future, so the common case needs no separate
    // allocation per timer. Ambiguous targets require explicit token revocation.
    timer_targets: HashMap<ObjRef, TimerTarget>,
}

#[derive(Debug)]
enum TimerTarget {
    One(ReactorToken),
    Shared(Vec<ReactorToken>),
}

impl Default for ReactorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ReactorRegistry {
    #[inline]
    const fn source_index(source: ReactorSource) -> usize {
        match source {
            ReactorSource::Timer => 0,
            ReactorSource::Worker => 1,
            ReactorSource::Pollable => 2,
        }
    }

    /// Creates a new empty registry.
    pub fn new() -> Self {
        Self {
            owner: NEXT_REGISTRY
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
                .expect("reactor registry identity space exhausted"),
            last_observation_id: 0,
            entries: Vec::new(),
            free_slots: Vec::new(),
            active_count: 0,
            active_by_source: [0; 3],
            timer_targets: HashMap::new(),
        }
    }

    /// Allocates a new registration slot for `target` from `source`.
    ///
    /// The target will be rooted by GC until this registration is completed,
    /// cancelled, or the registry is shut down.
    pub fn allocate(&mut self, target: ObjRef, source: ReactorSource) -> ReactorToken {
        self.last_observation_id = self.last_observation_id.checked_add(1).expect("reactor observation identity space exhausted");
        let (slot, generation) = if let Some(slot) = self.free_slots.pop() {
            let generation = self.generation(slot).expect("recycled reactor slot");
            (slot, generation.checked_add(1).expect("retired reactor slot recycled"))
        } else {
            let slot = u32::try_from(self.entries.len()).expect("reactor slot space exhausted");
            self.entries.push(None);
            (slot, 1)
        };
        let token = ReactorToken {
            owner: self.owner,
            slot,
            generation,
        };
        self.entries[slot as usize] = Some(ReactorRegistration {
            observation_id: self.last_observation_id,
            generation,
            state: RegistrationState::Active,
            target,
            source,
        });
        self.active_count += 1;
        self.active_by_source[Self::source_index(source)] += 1;
        if source == ReactorSource::Timer {
            self.timer_targets
                .entry(target)
                .and_modify(|entry| match entry {
                    TimerTarget::One(first) => *entry = TimerTarget::Shared(vec![*first, token]),
                    TimerTarget::Shared(tokens) => tokens.push(token),
                })
                .or_insert(TimerTarget::One(token));
        }
        token
    }

    /// Attempts to complete a registration by its token.
    ///
    /// If the token is valid, matches the current generation, and is in `Active` state:
    /// - Marks the registration as `Completed`;
    /// - Releases the slot to the free list;
    /// - Decrements active count;
    /// - Returns `Some(target)`.
    ///
    /// Stale, invalid, or already-completed tokens return `None` (settle-once).
    pub fn complete(&mut self, token: ReactorToken) -> Option<ObjRef> {
        self.complete_with_id(token).map(|(target, _)| target)
    }

    pub(super) fn complete_with_id(&mut self, token: ReactorToken) -> Option<(ObjRef, i64)> {
        self.retire(token, RegistrationState::Completed)
    }

    /// Cancels / invalidates a live registration.
    ///
    /// If active and matching, transitions to `Cancelled` and frees the slot.
    pub fn cancel(&mut self, token: ReactorToken) -> bool {
        self.retire(token, RegistrationState::Cancelled).is_some()
    }

    fn retire(&mut self, token: ReactorToken, state: RegistrationState) -> Option<(ObjRef, i64)> {
        if token.owner != self.owner {
            return None;
        }
        let entry = self.entries.get_mut(token.slot as usize)?.as_mut()?;
        if entry.generation != token.generation || entry.state != RegistrationState::Active {
            return None;
        }
        entry.state = state;
        let target = entry.target;
        let source = entry.source;
        self.active_count -= 1;
        self.active_by_source[Self::source_index(source)] -= 1;
        if token.generation < MAX_GENERATION {
            self.free_slots.push(token.slot);
        }
        if source == ReactorSource::Timer
            && let Entry::Occupied(mut indexed) = self.timer_targets.entry(target)
        {
            match indexed.get_mut() {
                TimerTarget::Shared(tokens) => {
                    tokens.retain(|&other| other != token);
                    if tokens.len() == 1 {
                        let remaining = tokens[0];
                        indexed.insert(TimerTarget::One(remaining));
                    }
                }
                TimerTarget::One(_) => {
                    indexed.remove();
                }
            }
        }
        Some((target, entry.observation_id))
    }

    pub(super) fn timer_for(&self, target: ObjRef) -> Option<ReactorToken> {
        match self.timer_targets.get(&target)? {
            TimerTarget::One(token) => Some(*token),
            TimerTarget::Shared(_) => None,
        }
    }

    /// Checks if a token is currently active.
    pub fn is_active(&self, token: ReactorToken) -> bool {
        self.active_source(token).is_some()
    }

    pub(super) fn active_source(&self, token: ReactorToken) -> Option<ReactorSource> {
        let entry = self.get(token.slot)?;
        (token.owner == self.owner && entry.generation == token.generation && entry.state == RegistrationState::Active).then_some(entry.source)
    }

    /// Returns the current generation of `slot`, if the slot exists.
    pub fn generation(&self, slot: u32) -> Option<u32> {
        self.get(slot).map(|entry| entry.generation)
    }

    /// Returns the entry at `slot`, if present.
    pub fn get(&self, slot: u32) -> Option<&ReactorRegistration> {
        let slot_idx = slot as usize;
        self.entries.get(slot_idx)?.as_ref()
    }

    /// Returns the number of currently active registrations.
    pub fn active_count(&self) -> usize {
        self.active_count
    }

    /// Returns `true` if there are any live, active registrations pending progress.
    pub fn has_active(&self) -> bool {
        self.active_count > 0
    }

    /// Returns whether at least one live registration of `source` remains.
    #[inline]
    pub fn has_active_source(&self, source: ReactorSource) -> bool {
        self.count_source(source) > 0
    }

    pub(super) fn count_source(&self, source: ReactorSource) -> usize {
        self.active_by_source[Self::source_index(source)]
    }

    /// Traces all completion targets for active registrations as GC roots.
    pub fn trace_roots(&self, tracer: &mut dyn FnMut(ObjRef)) {
        if !self.has_active() {
            return;
        }
        for entry in self.entries.iter().flatten() {
            if entry.state == RegistrationState::Active {
                tracer(entry.target);
            }
        }
    }

    /// Invalidate all active registrations and reset active counts (used on shutdown).
    pub fn shutdown(&mut self) {
        for (slot, entry) in self.entries.iter_mut().enumerate() {
            if let Some(e) = entry {
                if e.state == RegistrationState::Active {
                    e.state = RegistrationState::Cancelled;
                    if e.generation < MAX_GENERATION {
                        self.free_slots.push(slot as u32);
                    }
                }
            }
        }
        self.active_count = 0;
        self.active_by_source = [0; 3];
        self.timer_targets.clear();
    }

    pub(super) fn active_registrations(&self) -> impl Iterator<Item = (ReactorToken, &ReactorRegistration)> {
        self.entries
            .iter()
            .enumerate()
            .filter_map(move |(slot, entry)| {
                let registration = entry.as_ref()?;
                let token = ReactorToken {
                    owner: self.owner,
                    slot: slot as u32,
                    generation: registration.generation,
                };
                (registration.state == RegistrationState::Active).then_some((token, registration))
            })
            .take(self.active_count)
    }

    /// Returns diagnostic information for any unclosed/active registrations.
    pub fn active_entries(&self) -> Vec<(ReactorToken, ReactorSource, ObjRef)> {
        self.active_registrations().map(|(token, entry)| (token, entry.source, entry.target)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhausted_slot_cannot_be_reissued() {
        let mut registry = ReactorRegistry::new();
        let target = ObjRef::from_opaque_u64(1);
        let first = registry.allocate(target, ReactorSource::Worker);
        let last = ReactorToken {
            generation: MAX_GENERATION,
            ..first
        };
        registry.entries[first.slot as usize].as_mut().unwrap().generation = last.generation;
        assert!(registry.cancel(last));
        let next = registry.allocate(target, ReactorSource::Worker);
        assert_ne!(next.slot, first.slot);
        assert!(!registry.cancel(first));
        assert!(registry.is_active(next));
    }
}
