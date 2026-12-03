# SCO-010 — Eliminate whole-map materialization during ordinary semantic snapshot publication

Priority: **P0/P1**  
State: **OPEN / source-confirmed**  
Parent: OPT-005  
Primary source: `telos-semantic/src/session.rs`, `telos-semantic/src/snapshot.rs` and table/root types used by `SemanticSnapshot`  
Depends on: SCO-014.

## Problem

Semantic recomputation is already dependency-local, but publication still records a fixed whole-map cost:

```rust
stats.snapshot_full_map_materializations += 8;
stats.snapshot_roots_replaced += 8;
stats.type_store_snapshot_deep_copies = 0;
```

The source comment explicitly says several `BTreeMap` roots are still frozen wholesale while persistent-root migration remains incomplete.

This introduces an `O(workspace)` latency/memory floor even when only one body/product changed.

## First implementation task: identify the eight roots

Before changing representation, instrument/name every root counted by `snapshot_full_map_materializations`. Replace the aggregate-only increment with root-specific counters or a documented list.

For each root record:
- current mutable construction type;
- snapshot field type;
- whether old snapshot root could be pointer-reused;
- expected update granularity;
- whether consumers require ordered iteration;
- artifact serialization requirements.

## Recommended migration strategy

Do not rewrite all snapshot tables simultaneously. Migrate one root at a time to one of:

### Persistent map root

Use an immutable/persistent map where updates share unchanged structure.

### Module/declaration sharding

Represent:

```text
Arc<Map<ModuleId, Arc<ModuleShard>>>
```

and replace only changed module shards. This is often simpler and more memory-predictable than persistent maps for semantically module-owned data.

### Existing query-product-backed views

If a snapshot table merely flattens data already owned by query products, consider keeping a stable index of product arcs instead of copying values into another full map.

## Publication algorithm

For each migrated root:

1. determine exact changed keys/modules from semantic worklists/product changes;
2. if no relevant change, `Arc::clone` previous root;
3. if changed, clone/update only the persistent root path or changed shard;
4. publish new root;
5. increment `snapshot_roots_retained/replaced` accurately.

Avoid rebuilding a full table by iterating every ready query key at freeze time.

## Correctness/lifetime constraints

- snapshots remain immutable;
- previous snapshots remain valid for LSP readers;
- failed/cancelled transaction must not publish partially updated roots;
- deterministic iteration/serialization preserved;
- root sharing must not accidentally retain obsolete workspace generations indefinitely;
- diagnostics/source-span updates remain visible even if executable facts are reused;
- canonical immutable authority remains separate from workspace overlay authority.

## Memory trade-off

Persistent roots can reduce copying but increase retention if old snapshots stay referenced. Measure:
- live root nodes;
- retained snapshot count;
- peak RSS;
- bytes retained after LSP publication turnover.

If necessary, LSP publication may retain only a bounded number of snapshots, but that policy is outside this ticket unless current code already owns it.

## Tests

For each migrated root:

- no-change update -> pointer identity retained;
- unrelated body edit -> root retained if semantically unrelated;
- relevant key edit -> root replaced, unrelated shard pointers retained;
- removal -> old key absent;
- failed publication -> previous root remains current;
- concurrent LSP reader can hold old snapshot safely;
- cold snapshot equals incremental snapshot semantically.

Add a focused test that asserts ordinary body-only update yields:

```text
snapshot_full_map_materializations == 0
```

after all eight roots migrate.

## Acceptance

Final ticket closure requires:

- aggregate full-map materialization count zero for no-op/comment/private-body ordinary updates;
- changed root count matches actual semantic frontier;
- unchanged roots retained by pointer identity;
- cold/incremental snapshot equivalence;
- no type-store deep copies introduced;
- memory retention measured and bounded.

## Non-goals

- compact `QueryId` graph (SCO-013);
- lowering incrementality (SCO-011);
- changing language-visible snapshot semantics.
