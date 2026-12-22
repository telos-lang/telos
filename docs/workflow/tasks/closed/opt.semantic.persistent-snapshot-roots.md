---
ticket_code: T0125
---

# opt.semantic.persistent-snapshot-roots — Attribute and eliminate whole-map semantic snapshot publication

Priority: **P0/P1**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md)  
Primary sources: `telos-semantic/src/session.rs`, `snapshot.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability. Coordinate opt.semantic.semantic-db-transaction-delta-journal.

## Verified source fact

At publication end `session.rs` records:

```rust
stats.snapshot_full_map_materializations += 8;
stats.snapshot_roots_replaced += 8;
stats.type_store_snapshot_deep_copies = 0;
```

The surrounding comment says “several BTreeMap roots” are still frozen wholesale.

**Important:** the source does not enumerate eight named roots. The counter is a coarse observational placeholder. Do not interpret it as proof that exactly eight physical map copies occur.

## Phase 0 — replace estimate with attribution

Before changing representation:

1. identify each actual whole-map/root materialization in snapshot construction;
2. give it a stable metric name/category;
3. record element count copied/materialized;
4. identify source ownership and update granularity;
5. distinguish:
   - whole map clone/copy;
   - building a new map from all query products;
   - shallow Arc clone;
   - new small derived table;
   - required diagnostic/presentation rebuild.

After this, remove the hard-coded `+= 8` and increment counters at actual sites.

## Candidate roots visible in publication

The snapshot builder assigns many roots, including signatures, declarations, hierarchy, diagnostics, semantic graph, field/constructor products, conformance products, source/formal/data/enum/static/trait tables, structure shards, module function tables/routes, attribute tables and testing products.

Not all are necessarily part of the current “8”; attribution decides which matter.

## Root classification

For each expensive root choose one:

### Retain previous Arc unchanged
When no relevant product changed.

### Persistent map
For sparse key updates with ordered/deterministic requirements.

### Module/declaration shard
For naturally owner-local data:

```text
Arc<Map<ModuleId, Arc<ModuleShard>>>
```

### Query-backed index/view
If the snapshot is redundantly flattening already-Arc-owned query products.

## Change frontier

Do not compare entire maps to discover changes. Use existing data:

- revision recomputed/revalidated keys;
- `product_changes`;
- changed modules/shards;
- exact semantic contribution deltas.

Map those events to root-local key changes.

## Diagnostics/presentation caution

Source/span-only edits may leave executable facts unchanged but still require:

- diagnostics map updates;
- presentation source updates;
- documentation/source index changes.

Persistent roots must not turn semantic reuse into stale editor data.

## Retention risk

Persistent roots share structure across old snapshots. Measure:

- snapshot roots retained/replaced;
- live root nodes/entries;
- number of simultaneously referenced snapshots;
- RSS after repeated LSP edits.

Do not optimize copying by retaining unbounded history.

## Tests

After attribution:
- exact named materialization counters.

After migration:
- no-op -> previous root pointer reused;
- body-only edit -> unrelated roots/shards reused;
- relevant table edit -> only relevant path/shard replaced;
- deletion removes key;
- cancelled update leaves previous snapshot current;
- old LSP reader remains valid;
- cold/incremental snapshot semantic equivalence.

## Closure

The final goal is **zero actual whole-workspace map materializations** on no-op/comment/private-body ordinary updates, not merely setting a counter to zero.

## Follow-up implementation detail (2026-12-05)

Existing persistent roots remain accepted; census residual container entry copies and scans, not root handle copies. See [opt.semantic.retained-session-delta-floor](../open/opt.semantic.retained-session-delta-floor.md), [opt.semantic.live-universe-revisions](../open/opt.semantic.live-universe-revisions.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
