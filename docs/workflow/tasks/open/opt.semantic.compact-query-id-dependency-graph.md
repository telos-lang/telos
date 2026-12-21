---
ticket_code: T0128
---

# opt.semantic.compact-query-id-dependency-graph — Compact SemanticDb hot graph storage behind process-local QueryId

Priority: **P2 / measure first**  
State: **OPEN / representation cost not yet proven dominant**  
Parent: [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)  
Primary sources: `telos-semantic/src/db/key.rs`, `db/mod.rs`, `db/dependency.rs`, `db/scheduler.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability evidence.

## Verified source context

At this revision:

- `QueryKind::ALL` contains 52 families;
- `QueryScheduler` owns `BTreeSet<QueryKey>`;
- `SemanticDb` uses rich QueryKey values in query-state/product/index structures;
- scheduler `pop_next` clones the minimum QueryKey before removing it.

Typed QueryKey is excellent semantic/debug representation. The open question is whether storing/comparing it throughout hot graph structures becomes a meaningful memory/CPU cost at large scale.

## Measurement gate

Before coding, measure at representative large workspace sizes:

- live query count by kind;
- dependency edge count;
- reverse edge count;
- average/max key size where estimable;
- scheduler peak entries;
- B-tree node/entry memory where profiler permits;
- QueryKey clone/comparison counts or time proxy;
- fraction of semantic time in DB/index/scheduler versus providers.

If this is not material, defer the ticket.

## Target separation

```text
typed semantic identity: QueryKey
process-local storage identity: QueryId(u32)
```

Potential interner:

```rust
struct QueryInterner {
    key_to_id: HashMap<QueryKey, QueryId>,
    id_to_key: Vec<QueryKey>,
}
```

Hot structures can migrate incrementally:

1. scheduler;
2. dependency/reverse edges;
3. dirty/revision membership;
4. query state/product slot indexing.

Do not require a one-patch conversion.

## Persistence boundary

QueryId must **not** become persisted semantic identity.

Persisted incremental graph:

- serializes typed QueryKey or another stable typed key;
- reconstructs local QueryIds after load;
- remains deterministic independent of insertion/allocation order.

## Ordering

Current scheduler ordering is QueryKey BTree ordering. A numeric QueryId queue would change order if IDs follow insertion.

Preserve current deterministic ordering explicitly. Options:

- maintain scheduler priority keyed by canonical QueryKey order while edge storage uses QueryId;
- canonical priority tuple precomputed per QueryId;
- allocate IDs in canonical order only at frozen boundaries, not dynamic runtime.

Do not assume provider order is irrelevant until tests prove it.

## Transaction integration

opt.semantic.semantic-db-transaction-delta-journal may alter scheduler/dirty journaling. Coordinate representation changes so neither ticket creates a second temporary architecture.

Dense QueryId membership enables efficient:

- bitsets;
- epoch arrays;
- indexed undo records.

But transaction correctness comes first.

## Debuggability

All tracing/diagnostic/tooling surfaces should render QueryKey. QueryId can appear as supplemental local diagnostic ID but must not replace readable semantic identity.

## Tests

- equal QueryKey -> same QueryId;
- round-trip;
- dynamic insertion/removal;
- dependency invalidation;
- scheduler deterministic order;
- transaction rollback;
- persisted graph produced with one insertion order loads under another;
- artifact/diagnostics deterministic;
- large graph memory benchmark.

## Closure

Only implement broadly if measured DB representation cost justifies complexity. Success requires reduced graph memory/lookup cost without changing typed semantics, persistence, or deterministic scheduling.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.remaining-hotspots-and-deferrals](opt.compile.remaining-hotspots-and-deferrals.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
