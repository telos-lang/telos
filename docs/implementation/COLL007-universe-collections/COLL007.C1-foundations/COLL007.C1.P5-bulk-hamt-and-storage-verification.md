---
id: COLL007.C1.P5
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_PASS
---

# P5 — Bulk HAMT construction and storage verification

Worktree: const-data; branch feat/const-data. Concurrent callable/artifact
changes preserved; no new executable schema tag allocated.

## Production implementation

- Cached distinct key classes now build HAMT branches directly by stable
  partition on successive hash fragments. Leaf, collision and branch nodes
  are allocated once. Full-hash collision bucket order is preserved.
- Map/Set freeze constructs the order index and HAMT in one callback-free
  heap-only operation. No incremental intermediate versions are published.
- Collision insert/replace no longer creates an unused leaf object.
- Heap byte accounting includes the boxed HAMT node plus the actual
  collision-entry or branch-child slice. The previous estimates counted
  the arena slot only and significantly undercounted collision history.
  This does not change object-count GC triggering.

## Verification and measurement

Seven native order/keyed regressions passed, including differential bulk vs
incremental for 257 mixed signed, deep-fragment and collision hashes. The
new bulk-only tree retains every allocated node after forced collection.
One heap accounting regression passed. The existing 33-entry Map/Set source
freeze integration passed against the bulk implementation before the final
heap-only signature cleanup; seven native tests passed after that cleanup.

Corrected debug-profile P17 probe (single exploratory run):

| entries | distribution | incremental ns | bulk ns | incremental bytes | bulk bytes |
| ---: | --- | ---: | ---: | ---: | ---: |
| 128 | distributed | 188667 | 194542 | 100088 | 34312 |
| 1024 | distributed | 1053458 | 824667 | 1049880 | 281832 |
| 4096 | distributed | 5084209 | 3203000 | 5043784 | 1098856 |
| 128 | collision | 124083 | 47500 | 289760 | 4296 |
| 1024 | collision | 4001792 | 19709 | 16998368 | 32968 |
| 4096 | collision | 48472000 | 69125 | 269320160 | 131272 |

Byte estimates count heap objects before GC, not process RSS or transient
Rust-side partition allocations. P3/P4 estimates omitted the HAMT payload
and cannot be compared directly. Both P18 probes also passed after correcting
accounting. At 32x churn, latest-only sparse/rebuilt retained bytes are
65,264/64,600; with 40 historical versions, 2,213,632/2,226,944.
Automatic compaction remains unselected.

## C02 source-level probe

Added a live-Universe test harness in telos-cli/tests/universe_edits.rs and
a source fixture in telos-cli/tests/fixtures/collection_storage_probe.telos.
The test appends a bridge only to a private copy of Universe, exposes the
copied module, and uses an isolated project entry to call the bridge.
No production access relaxation is needed. It checks exact same/different
generic storage, empty/widened storage, freezeSlice, copy, thaw, membership,
and isolation. Source execution result will be appended below.

## Promotion and portability gates

C02 artifact integration remains outstanding; current executable schema v21
changes are concurrent. The storage spec makes constant serialization
conditional on admission to static/materializable values; no mutable builder
constant should be added. PersistentVector source draft still uses stale
btree_storage imports and an ordinary class under Value. The authoritative
class model admits ordinary user classes only in the Object stratum (except
state-free abstract Data bases); the source-first representation needs
a private product-data constructor or a separately approved opaque Value
mechanism, plus exact structural identity through its recursive sum/Option
nodes. VM semantic_same currently lacks a general ADT structural comparison;
do not claim vector egal until that is verified. R003, R001/R006 remain open.

No release-profile or full-workspace certification.

## Checked storage probe outcome

The rebuilt live-source CLI compiled successfully. The corrected probe uses a
temporary project and imports the exact module route `verifyStorage()`.
The manual equivalent of the ignored CLI regression exited 65 after 90.31s,
before guest fixture execution, with 31 semantic diagnostics (unresolved P,
static kind mismatches, generic constraints, inherent impl on Type aliases,
and unsupported bodyless inherent members). The compact CLI output does not
attribute these diagnostics to individual modules; do not claim a causal
regression or source retention success. The new Rust harness itself was not
executed via cargo. See p5-storage-source-blocker.log.
Reproduce using:

    RUSTFLAGS='' cargo test -p telos-cli --test universe_edits dense_storage_checked_generic_retention -- --ignored --nocapture

Twelve positive focused invocations: seven native keyed regressions, one
memory accounting regression, three explicit P17/P18 probes, and one source
Map/Set freeze test (before the final heap-only signature cleanup). One
checked storage probe blocked. Scoped git diff --check passed.
