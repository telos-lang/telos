//! Command-local portable decoding. No native IDs, receipt decisions, paths or
//! mutable input assumptions cross the receiving graph boundary.
use super::super::telosc_staging::{StagedCompilerSections, TeloscStagingError};
use super::{AllocationBudget, StagedTeloscCompilerWire, ValidationLimits};
use std::cell::RefCell;
use std::ops::Range;
use std::sync::{Arc, Condvar, Mutex};

const MAX_RETAINED: usize = 256 << 20;
const MAX_ENTRIES: usize = 128;

/// A single Archon toolchain selection owns this transaction. Workers install
/// the same handle only for the dynamic extent of their own plan execution.
#[derive(Clone, Default)]
pub struct ArtifactDecodeTransaction(Arc<SharedCache>);

#[derive(Default)]
struct SharedCache {
    cache: Mutex<Cache>,
    ready: Condvar,
    #[cfg(test)]
    waiting: Condvar,
}

// Only the producer owns this guard. A failed decode or unwind cannot leave
// the digest pending. Waiters recheck limits, bytes and their own budgets.
struct Producer<'a>(&'a SharedCache, blake3::Hash);

impl Drop for Producer<'_> {
    fn drop(&mut self) {
        let mut cache = self.0.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.pending.retain(|hash| *hash != self.1);
        self.0.ready.notify_all();
    }
}

thread_local! {
    static CURRENT: RefCell<Vec<(std::rc::Rc<()>, ArtifactDecodeTransaction)>> = const { RefCell::new(Vec::new()) };
}

struct Scope(std::rc::Rc<()>);

impl Drop for Scope {
    fn drop(&mut self) {
        CURRENT.with_borrow_mut(|stack| stack.retain(|(id, _)| !std::rc::Rc::ptr_eq(id, &self.0)));
    }
}

impl ArtifactDecodeTransaction {
    /// Scope this thread to the transaction, including nested builder calls.
    #[must_use]
    pub fn enter(&self) -> impl Drop + use<> {
        let scope = Scope(std::rc::Rc::new(()));
        CURRENT.with_borrow_mut(|stack| stack.push((scope.0.clone(), self.clone())));
        scope
    }
}

#[cfg(feature = "perf-observability")]
pub(super) fn retained_charge() -> usize {
    CURRENT.with_borrow(|stack| {
        stack
            .last()
            .and_then(|(_, tx)| tx.0.cache.lock().ok().map(|cache| cache.retained))
            .unwrap_or_default()
    })
}

#[derive(Default)]
struct Cache {
    entries: Vec<Arc<Entry>>,
    pending: Vec<blake3::Hash>,
    retained: usize,
    #[cfg(test)]
    waiters: usize,
}

struct Entry {
    hash: blake3::Hash,
    bytes: Box<[u8]>,
    limits: ValidationLimits,
    charge: usize,
    wire: Arc<StagedTeloscCompilerWire>,
    metadata: Range<usize>,
    executable: Option<Range<usize>>,
    test_entries: Option<Range<usize>>,
}

pub(super) struct Transport<'a> {
    pub metadata: &'a [u8],
    pub executable: Option<&'a [u8]>,
    pub test_entries: Option<&'a [u8]>,
}

impl<'a> From<StagedCompilerSections<'a>> for Transport<'a> {
    fn from(sections: StagedCompilerSections<'a>) -> Self {
        Self {
            metadata: sections.metadata,
            executable: sections.executable,
            test_entries: sections.test_entries,
        }
    }
}

type Decoded<'a> = Result<(Arc<StagedTeloscCompilerWire>, Transport<'a>), TeloscStagingError>;

fn cold<'a>(bytes: &'a [u8], limits: &ValidationLimits, budget: &mut AllocationBudget) -> Decoded<'a> {
    StagedTeloscCompilerWire::decode(bytes, limits, budget).map(|(wire, sections)| (Arc::new(wire), sections.into()))
}

pub(super) fn decode<'a>(bytes: &'a [u8], limits: &ValidationLimits, budget: &mut AllocationBudget) -> (Decoded<'a>, &'static str) {
    let Some(transaction) = CURRENT.with_borrow(|stack| stack.last().map(|(_, tx)| tx.clone())) else {
        return (cold(bytes, limits, budget), "unscoped");
    };
    if bytes.len() > MAX_RETAINED || bytes.len() as u64 > limits.max_artifact_bytes {
        return (cold(bytes, limits, budget), "oversize");
    }
    let hash = blake3::hash(bytes);
    let shared = &transaction.0;
    let (candidate, _producer) = {
        let mut cache = shared.cache.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(entry) = cache
                .entries
                .iter()
                .find(|entry| entry.hash == hash && entry.limits == *limits && entry.bytes.len() == bytes.len())
            {
                break (Some(Arc::clone(entry)), None);
            }
            if cache.pending.contains(&hash) {
                #[cfg(test)]
                {
                    cache.waiters += 1;
                    shared.waiting.notify_all();
                }
                cache = shared.ready.wait(cache).unwrap_or_else(|e| e.into_inner());
                #[cfg(test)]
                {
                    cache.waiters -= 1;
                }
            } else if cache.entries.len() + cache.pending.len() >= MAX_ENTRIES || bytes.len() > MAX_RETAINED - cache.retained {
                drop(cache);
                return (cold(bytes, limits, budget), "capacity");
            } else {
                cache.pending.push(hash);
                break (None, Some(Producer(shared, hash)));
            }
        }
    };
    if let Some(entry) = candidate
        && entry.bytes.as_ref() == bytes
    {
        // The decoder commits each successful nested child into its parent.
        // No allocations are refunded. Under the identical section limits the
        // cumulative debit covers every child peak. Run the decoder itself on
        // exhaustion to preserve the first failure and transactional rollback.
        if budget.reserve_bytes(entry.charge).is_err() {
            return (cold(bytes, limits, budget), "budget");
        }
        let transport = Transport {
            metadata: &bytes[entry.metadata.clone()],
            executable: entry.executable.clone().map(|range| &bytes[range]),
            test_entries: entry.test_entries.clone().map(|range| &bytes[range]),
        };
        return (Ok((Arc::clone(&entry.wire), transport)), "hit");
    }
    let before = budget.requested();
    let decoded = cold(bytes, limits, budget);
    if let Ok((wire, transport)) = &decoded {
        let charge = budget.requested() - before;
        let cost = charge
            .saturating_add(bytes.len())
            .saturating_add(std::mem::size_of::<Entry>())
            .saturating_add(std::mem::size_of::<StagedTeloscCompilerWire>());
        // Catalogs have a separate decode ledger. Do not retain them under the
        // ordinary wire allowance.
        if cost <= MAX_RETAINED
            && wire.test_catalog_v2.is_none()
            && let Ok(mut cache) = shared.cache.lock()
            && cache.entries.len() < MAX_ENTRIES
            && cost <= MAX_RETAINED - cache.retained
            && !cache.entries.iter().any(|entry| entry.hash == hash && entry.limits == *limits)
        {
            let range = |section: &[u8]| {
                // The bounded container parser produced subslices of these bytes.
                let start = section.as_ptr().addr() - bytes.as_ptr().addr();
                start..start + section.len()
            };
            cache.entries.push(Arc::new(Entry {
                hash,
                bytes: bytes.into(),
                limits: *limits,
                charge,
                wire: Arc::clone(wire),
                metadata: range(transport.metadata),
                executable: transport.executable.map(range),
                test_entries: transport.test_entries.map(range),
            }));
            cache.retained += cost;
        } else {
            return (decoded, "uncached");
        }
    }
    (decoded, "miss")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_scopes_do_not_restore_dropped_commands() {
        let first = ArtifactDecodeTransaction::default();
        let second = ArtifactDecodeTransaction::default();
        let a = first.enter();
        let b = second.enter();
        drop(a);
        CURRENT.with_borrow(|s| assert!(Arc::ptr_eq(&s.last().unwrap().1.0, &second.0)));
        drop(b);
        CURRENT.with_borrow(|s| assert!(s.is_empty()));
    }

    #[test]
    #[ignore = "requires a pinned full Universe"]
    fn portable_decode_replays_exact_charge_and_coalesces_waiters() {
        let limits = ValidationLimits::default();
        let universe =
            crate::modules::canonical_artifact::load_universe_telosc(std::path::Path::new(&std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH").unwrap()), &limits)
                .unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(
            root.join("Archon.toml"),
            "[package]\nname = \"transport\"\nnamespace = \"transport\"\nversion = \"0.1.0\"\n[lib]\n",
        )
        .unwrap();
        std::fs::write(root.join("src/.telos"), "export value\nlet value = 1\n").unwrap();
        let bytes = super::super::build_full_package_telosc(root, &universe, &[], &limits).unwrap().bytes;
        let mut full = AllocationBudget::new(usize::MAX);
        let _ = cold(&bytes, &limits, &mut full).unwrap();
        let charge = full.requested();
        let mut exact = AllocationBudget::new(charge);
        let _ = cold(&bytes, &limits, &mut exact).unwrap();
        assert_eq!(exact.remaining(), 0);

        let tx = ArtifactDecodeTransaction::default();
        let start = std::sync::Barrier::new(4);
        let results = std::thread::scope(|scope| {
            let handles = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        let _scope = tx.enter();
                        let mut budget = AllocationBudget::new(charge + 17);
                        budget.reserve_bytes(17).unwrap();
                        start.wait();
                        let (result, kind) = decode(&bytes, &limits, &mut budget);
                        assert_eq!(budget.remaining(), 0);
                        (result.unwrap().0, kind)
                    })
                })
                .collect::<Vec<_>>();
            handles.into_iter().map(|handle| handle.join().unwrap()).collect::<Vec<_>>()
        });
        assert_eq!(results.iter().filter(|(_, kind)| *kind == "miss").count(), 1);
        assert_eq!(results.iter().filter(|(_, kind)| *kind == "hit").count(), 3);
        assert!(results.iter().all(|(wire, _)| Arc::ptr_eq(&results[0].0, wire)));

        let _scope = tx.enter();
        let mut short = AllocationBudget::new(charge - 1);
        let expected = cold(&bytes, &limits, &mut short).err().unwrap();
        let (result, kind) = decode(&bytes, &limits, &mut short);
        assert_eq!(kind, "budget");
        assert_eq!(result.err().unwrap().to_string(), expected.to_string());
        assert_eq!(short.requested(), 0);
        let strict = ValidationLimits {
            max_section_count: 0,
            ..limits
        };
        assert!(decode(&bytes, &strict, &mut full).0.is_err());
        let cache = tx.0.cache.lock().unwrap();
        assert_eq!(cache.entries.len(), 1);
        assert!(cache.pending.is_empty());
        assert!(cache.retained <= MAX_RETAINED);
        eprintln!("wire charge={charge} retained estimate={}", cache.retained);
        drop(cache);

        // Two successful children exhaust the parent exactly. A failed child
        // must preserve both its own and its parent's pre-existing debit.
        let mut parent = AllocationBudget::new(2 * charge + 13);
        parent.reserve_bytes(13).unwrap();
        for allowance in [charge - 1, charge, charge] {
            let before = parent.requested();
            let mut child = parent.child(allowance);
            let mut oracle = parent.child(allowance);
            let expected = cold(&bytes, &limits, &mut oracle);
            let (actual, kind) = decode(&bytes, &limits, &mut child);
            assert_eq!(actual.as_ref().err().map(ToString::to_string), expected.as_ref().err().map(ToString::to_string));
            assert_eq!(child.requested(), oracle.requested());
            if allowance == charge {
                assert_eq!(kind, "hit");
                parent.commit_child(child).unwrap();
                assert_eq!(parent.requested(), before + charge);
            } else {
                assert_eq!(kind, "budget");
                assert!(actual.is_err());
                assert_eq!(child.requested(), 0);
                assert_eq!(parent.requested(), before);
            }
        }
        assert_eq!(parent.remaining(), 0);

        // Force a digest collision at the lookup boundary without changing
        // the decoder. A same-length damaged container must still fail cold.
        let mut damaged = bytes.clone();
        damaged[0] ^= 1;
        {
            let mut cache = tx.0.cache.lock().unwrap();
            Arc::get_mut(&mut cache.entries[0]).unwrap().hash = blake3::hash(&damaged);
        }
        let mut oracle = AllocationBudget::new(charge);
        let mut actual = oracle.clone();
        let expected = cold(&damaged, &limits, &mut oracle).err().unwrap();
        let (rejected, kind) = decode(&damaged, &limits, &mut actual);
        assert_ne!(kind, "hit");
        assert_eq!(rejected.err().unwrap().to_string(), expected.to_string());
        assert_eq!(actual.requested(), oracle.requested());

        // Fill the real entry limit with compatible, distinct policies.
        let saturated = ArtifactDecodeTransaction::default();
        let _saturated = saturated.enter();
        for i in 0..=MAX_ENTRIES {
            let policy = ValidationLimits {
                max_artifact_bytes: limits.max_artifact_bytes + i as u64,
                ..limits
            };
            let mut budget = AllocationBudget::new(charge);
            let (result, kind) = decode(&bytes, &policy, &mut budget);
            assert!(result.is_ok());
            assert_eq!(kind, if i == MAX_ENTRIES { "capacity" } else { "miss" });
            assert_eq!(budget.remaining(), 0);
        }
        assert_eq!(saturated.0.cache.lock().unwrap().entries.len(), MAX_ENTRIES);
        assert_eq!(decode(&bytes, &limits, &mut full).1, "hit");
        eprintln!("child allowances verified, collision rejected, capacity={MAX_ENTRIES}");

        // Cancel a producer after all waiters have actually entered the
        // condition variable. Exactly one waiter must take over the work.
        let interrupted = ArtifactDecodeTransaction::default();
        let shared = &interrupted.0;
        let digest = blake3::hash(&bytes);
        shared.cache.lock().unwrap().pending.push(digest);
        std::thread::scope(|scope| {
            let producer = Producer(shared, digest);
            let waiters = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        let _guard = interrupted.enter();
                        let mut budget = AllocationBudget::new(charge);
                        let (result, kind) = decode(&bytes, &limits, &mut budget);
                        assert!(result.is_ok());
                        assert_eq!(budget.remaining(), 0);
                        kind
                    })
                })
                .collect::<Vec<_>>();
            let (cache, _) = shared
                .waiting
                .wait_timeout_while(shared.cache.lock().unwrap(), std::time::Duration::from_secs(5), |cache| cache.waiters < 4)
                .unwrap();
            assert_eq!(cache.waiters, 4);
            drop(cache);
            drop(producer);
            let outcomes = waiters.into_iter().map(|thread| thread.join().unwrap()).collect::<Vec<_>>();
            assert_eq!(outcomes.iter().filter(|kind| **kind == "miss").count(), 1);
            assert_eq!(outcomes.iter().filter(|kind| **kind == "hit").count(), 3);
            assert!(shared.cache.lock().unwrap().pending.is_empty());
            eprintln!("cancelled producer, waiter outcomes={outcomes:?}");
        });
    }
}
