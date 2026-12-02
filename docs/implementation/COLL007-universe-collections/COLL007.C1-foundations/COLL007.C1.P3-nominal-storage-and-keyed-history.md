---
id: COLL007.C1.P3
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_PASS
---

# P3 — Nominal storage and persistent keyed history

2026-11-30, feat/const-data, baseline HEAD d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8.
Worktree already dirty with concurrent callable/artifact work; no reset, commit, or staging.

## Implemented

- Distinct Universe nominal BoundedStorage<T> (Object) and FrozenStorage<T> (Value).
  Source: packages/universe/src/collection/dense_storage.telos; internal methods,
  exported from owning module only, not the root/prelude.
- Dedicated heap variants sharing existing BufferObject and VectorObject payloads.
  Class registration, source native descriptors, GC, size accounting and rendering
  follow their distinct identities. Public Buffer/Vector/Array accessors do not alias them.
- Checked construction, initialized-prefix read/write/insert/remove/push, shallow
  independent freeze/freezeSlice, copying and thaw. Reuse generic storage mechanics.
- VM semantic_same for FrozenStorage checks exact applied type equivalence and
  recursively compares ordered elements; roots both operands. Missing retained type
  evidence is not accepted as equality for distinct host allocations.
- Persistent keyed removal of the final live entry returns the canonical empty
  backing; subsequent insert starts at ordinal zero, old versions remain intact.
- Cached-leaf traversal used by live_entries; cached-hash distinct insertion skips
  full collision scans (absence is already established by caller).
- Test-only callback-free rebuild probe, not an automatic compaction policy.
  Full hash collision regression checks representative, value, ordinal and cached hash.

## Verification

Commands (RUSTFLAGS='' for each; use 64 MiB RUST_MIN_STACK for canonical tests):

    cargo test -p telos-core --lib primitive::dense_storage::tests -- --test-threads=1
    cargo test -p telos-core --lib primitive::persistent_keyed::order_cursor_tests -- --test-threads=1
    cargo test -p telos-core --lib primitive::persistent_keyed::order_cursor_tests::p18_churn_rebuild_probe -- --ignored --nocapture --test-threads=1
    cargo test -p telos-core --lib modules::canonical_universe::tests::canonical_universe_program_is_process_singleton -- --test-threads=1
    cargo test -p telos-core --lib vm::bootstrap::tests::full_vm_publishes_semantic_roots_only_after_source_bootstrap -- --test-threads=1

Three storage tests and four order/native Map tests pass (two of the latter
are P2 reruns); the ignored probe passes when run explicitly. Native source
surface regeneration succeeded (560 records from the live tree). Storage
source parses. Canonical Universe product and full guest bootstrap tests pass,
unlike the earlier guest-initialization failure. This does not certify all
source integration fixtures, nor prove exact applied-type retention on every
source dispatch path.

## Exploratory native P18 result

Debug test profile; integer-key Map backing, 128 live entries, rolling remove
oldest/insert new, retain each 100th historical version. 100 digest scans per
state. Single run, integer key digest only; timings are not release benchmarks.

| Order/live ratio | Sparse ns/entry | Rebuilt ns/entry | Rebuild ns |
| ---: | ---: | ---: | ---: |
| 1 | 60 | 60 | 241666 |
| 2 | 93 | 61 | 236291 |
| 4 | 130 | 61 | 218125 |
| 8 | 218 | 61 | 243875 |
| 32 | 782 | 60 | 354042 |

Estimated allocated heap delta per rebuild: 231064 bytes (includes intermediate
uncollected objects, not retained bytes). Rebuild preserves all current pairs,
encounter order and key digest; after forced GC all saved historical pairs
and both current versions are checked. Test uses existing from_hashed_entries,
not a new runtime threshold. No production compaction threshold selected:
full P18 needs release workloads, both collection families, callback counts,
retained bytes/GC and threshold amortization.

## Remaining gates

- C02 source-level applied-type retention and portable FrozenStorage artifact
  representation. Do not encode as Vector or frozen Array, or serialize a
  process-local type handle. Coordinate with ongoing executable schema changes.
  Mutable bounded storage must not be serialized as a static Value.
- PersistentVector draft parses, but source promotion requires real storage
  calls and logical-element Value egal semantics; ordinary source Value
  classes do not yet have a certified representation-independent egal path.
  Do not implement egal as an overridable Eq route.
- RingBuffer and mutable peers: R003 final mutation/iterator semantics and
  canonical diagnostic. No ratification claimed.
- R001/R006: stable retained bilateral ordering and Hash/KeyEq evidence;
  B-tree and comparison-safe heap promotion depends on these gates.
- P18 full compaction and persistent builders; compiler specialization and
  release measurements P01–P19 remain outstanding.
- Do not claim full C1 or COLL007 closure.

Logs are adjacent; integration rerun recorded separately.


## Final P3 verification addendum

- Corrected const override checking to class-side-only in
  telos-semantic/src/checker/declaration.rs, following static-evaluation §15.4.
  Ordinary Object instance equality overrides remain legal even when the
  inherited native Any instance implementation is const. Finality and the
  prohibition on const class-instance methods are unchanged.
- Six const declaration tests passed, including the new regression.
- The two previously failing collision/reentrant-GC fixtures both passed on
  retry. Together with the initial three passing fixtures, all five P2
  integration blockers have now passed across the two invocations.
- Added a deterministic initialized-prefix differential test across capacities
  0, 1, 2, 3, 32, 33, 512 operations each (3072 operations); the final storage
  suite passed all four tests.
- Native surface generator --check passed (560 primitive declarations).
- Focused git diff --check passed. No commit or staging.

Final P3 counts: 4 storage, 4 persistent keyed, 6 const declaration, 5 formerly
blocked collection integration, 2 canonical Universe gates, 1 explicit
exploratory probe = 22 distinct passing tests across invocations. Earlier
initial integration failures are preserved in p3-integration-initial.log.
Full workspace and artifact round-trip gates are not certified.
