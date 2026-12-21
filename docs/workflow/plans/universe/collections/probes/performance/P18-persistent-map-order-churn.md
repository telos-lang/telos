# P18 — persistent Map/Set order cursor and churn/tombstones

- Status: PROPOSED
- Subsystem: PersistentKeyed encounter-order trie, MapIter/SetIter, persistent remove/reinsert.
- Hypothesis: current traversal pays one root-to-leaf order-trie descent per historical ordinal and persistent churn can make historical ordinal count much larger than live size.
- Baseline: `KeyedIterObject {source,cursor,done}` + `persistent_order::get` per ordinal.
- Candidate A: cached 32-slot order leaf in the iterator.
- Candidate B: measured tombstone compaction using callback-free cached-hash rebuild.

## Workloads

### Dense traversal

Build without removals at:

```text
n = 0,1,31,32,33,1k,10k,100k
```

Measure full Map and Set iteration.

### Churn

Start with N live keys.

Repeat R times:

1. remove oldest live key;
2. insert one new distinct key.

Ratios:

```text
orderLen/liveLen ~= 1x, 2x, 4x, 8x, 32x
```

Then measure:

- full iteration;
- Map.hash / Set.hash;
- freeze/thaw conversion;
- equality where order cursor participates.

### Persistent history

Retain every 100th historical version while churning.

Compaction of the newest result must not mutate or invalidate older values.

## Metrics

- order-trie descents;
- order nodes/slots visited;
- live entries yielded;
- tombstones visited;
- ns/live-entry;
- allocations/iteration;
- bytes retained by latest value;
- bytes retained with version chain;
- compaction rebuild entries/bytes/time;
- GC pressure.

## Candidate compaction thresholds

Measure at least:

```text
orderLen >= 64 && orderLen > 2 * liveLen
orderLen >= 64 && orderLen > 3 * liveLen
orderLen >= 128 && orderLen > 4 * liveLen
```

Do not select a threshold from intuition.

## Correctness controls

Compacted result preserves:

- key representatives;
- mapped values;
- live encounter order;
- key evidence lineage;
- extensional equality/hash;
- historical versions.

Compaction runs no user Hash/KeyEq callbacks.

## Decision

Cached-leaf traversal should land if it removes most repeated order descents without materially enlarging iterator/GC cost.

Compaction lands only if churn workloads show material current-version traversal/memory harm and the amortized rebuild cost is favorable.

## P4 evidence — 2026-11-30

Candidate A implemented; empty order subtrees are now pruned and traversal skips
missing subtree spans. Dense order indexes are constructed bottom-up. See the
[P4 receipt](../../../../../../implementation/COLL007-universe-collections/COLL007.C1-foundations/COLL007.C1.P4-sparse-order-and-bulk-construction.md)
for native debug timings and post-GC retained-memory results. Automatic
compaction remains unselected pending broader workloads and release evidence.
