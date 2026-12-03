# SCO-013 — Intern semantic QueryKey values into compact QueryId graph storage

Priority: **P2**  
State: **OPEN / measure first**  
Parent: OPT-005  
Primary sources: `telos-semantic/src/db/mod.rs`, `db/key.rs`, `db/dependency.rs`, `db/scheduler.rs`  
Depends on: SCO-014. Do not start until query graph memory/key costs are measured.

## Problem

The semantic DB hot structures use `BTreeMap<QueryKey, ...>` and `BTreeSet<QueryKey>`. `QueryKey` is a rich typed enum whose variants can contain module IDs, declarations, callables, selectors and strings.

This is excellent for readability and deterministic ordering, but it means dependency traversal/scheduling can pay:
- repeated rich-key comparisons;
- key clones;
- tree-node allocation;
- logarithmic lookup with pointer-heavy traversal;
- duplicated typed key storage across maps/sets/edges.

For large workspaces with hundreds of thousands or millions of query products, compact IDs may materially reduce memory and CPU.

## Gate: prove this matters

Before implementation, record:
- total query count by kind;
- total dependency edge count;
- average/max dependencies;
- estimated/observed bytes in query-state maps, dependency maps and scheduler;
- rich-key clone/comparison counters if practical;
- percentage of semantic time in DB lookup/scheduler/index code.

If costs are small compared with providers, defer this ticket.

## Target model

```rust
#[repr(transparent)]
struct QueryId(u32);

struct QueryInterner {
    key_to_id: HashMap<QueryKey, QueryId>,
    id_to_key: Vec<QueryKey>,
}
```

Hot storage becomes conceptually:

```rust
states: Vec<QueryState>
products: Vec<Option<Arc<SemanticProduct>>>
dependencies: Vec<SmallVec<[DependencyEdgeId; 4]>>
reverse: Vec<SmallVec<[QueryId; 4]>>
dirty: DenseBitSet
scheduled: DenseBitSet
```

Do not require this exact representation in one patch. The first step can intern keys while retaining maps keyed by `QueryId`.

## Determinism

QueryId allocation order is process-local and **must not become serialized semantic identity** unless allocation is explicitly canonicalized.

Serialization/persistence should:
- emit typed `QueryKey` values in canonical order;
- resolve local QueryIds back to typed keys;
- rebuild process-local IDs on load.

Diagnostics/debug APIs should present `QueryKey`, not opaque integers.

## Transaction journal

SCO-013 must preserve `SemanticDbUndoJournal` semantics. Dense vectors can simplify undo, but product/state mutations still require exact rollback. Do not trade allocation performance for coarse full-vector snapshots.

## Module ownership index

`query_keys_by_module` can become module -> compact QueryId list/set. Retire/purge operations should avoid reconstructing full keys except at boundaries.

## Scheduler

A deterministic scheduler over QueryIds cannot simply use numeric allocation order. If canonical priority/order is semantically/test-visible, maintain:
- a priority tuple derived from QueryKey; or
- bucketed kind priority + stable typed ordering for ties.

Do not silently change provider order if convergence/diagnostics depend on it.

## Tests

- interner roundtrip QueryKey <-> QueryId;
- no duplicate IDs for equal keys;
- purge/retire dependency cleanup;
- transaction rollback;
- incremental graph serialization roundtrip independent of local ID assignment;
- deterministic diagnostics/artifact output across different query allocation orders;
- large synthetic graph memory benchmark.

## Acceptance

- measured graph memory or DB CPU improves enough to justify complexity;
- typed external APIs/debugging remain available;
- persisted format does not depend on ephemeral QueryId;
- no correctness/determinism regressions;
- transaction/cancellation semantics preserved.

## Non-goals

- redesigning semantic query granularity;
- changing QueryKey semantic identity;
- using QueryId as stable artifact identity.
