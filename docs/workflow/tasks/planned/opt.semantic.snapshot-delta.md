---
ticket_code: T0142
---

# opt.semantic.snapshot-delta — Eliminate retained-session global copy and scan floors

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **9 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High for small edits in large workspaces**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: opt.compile.qualification-baseline; coordinate opt.compile.scheduler-delta-journal and opt.semantic.retained-session-delta-floor; independent of portable body values.

## Existing ownership

- [opt.compile.scheduler-delta-journal](../open/opt.compile.scheduler-delta-journal.md)
- [opt.semantic.retained-session-delta-floor](../open/opt.semantic.retained-session-delta-floor.md)
- [opt.semantic.semantic-db-transaction-delta-journal](../open/opt.semantic.semantic-db-transaction-delta-journal.md)
- [opt.semantic.persistent-snapshot-roots](../closed/opt.semantic.persistent-snapshot-roots.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Retained session clones several maps/roots; actual cost varies between Arc/root handle, entry clone and deep copy. Scheduler clone is conditional in scheduler_mut; production caller census is required. Existing persistent roots and dirty journals must be preserved.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/session.rs#L2232`](../../../../telos-semantic/src/session.rs#L2232)
- [`telos-semantic/src/session.rs#L2818`](../../../../telos-semantic/src/session.rs#L2818)
- [`telos-semantic/src/session.rs#L4357-L4360`](../../../../telos-semantic/src/session.rs#L4357-L4360)
- [`telos-semantic/src/session.rs#L5511-L5512`](../../../../telos-semantic/src/session.rs#L5511-L5512)
- [`telos-semantic/src/session.rs#L11671`](../../../../telos-semantic/src/session.rs#L11671)
- [`telos-semantic/src/db/mod.rs#L679-L700`](../../../../telos-semantic/src/db/mod.rs#L679-L700)

## Required target

Small edits touch only contribution-local state; previous snapshots remain immutable and rollback/publication atomic. Select representation per measured collection, not a blanket persistent-map conversion.

## Implementation sequence

1. Inventory each transaction-entry, comparison, freeze and publication clone/scan: concrete container, ownership, entries, bytes, previous-reader lifetime and measured time. Census scheduler_mut production callers before activating its residual work.
2. Use existing contribution delta and mutation sites to identify changed/retired modules/declarations/callables and dependency edges. Eliminate rediscovery by full scans only where complete removal/readd and diagnostics authority proven.
3. For measured dominant roots select existing per-key journal, persistent root or per-module shared shard; preserve deterministic ordering and old snapshot readers. Avoid mutable published snapshots and keep retained TypeStore identity semantics.
4. Where scheduler clone is exercised materially, replace open-ended mutable exposure with journaled operations and restore membership/order on rollback. If no material production path, record deferral under opt.compile.scheduler-delta-journal.
5. Exercise failpoints for each root and stage, cancellation and edit/revert; measure retained-history growth independently of workspace size. Reconcile opt.semantic.retained-session-delta-floor rather than creating parallel snapshot authority.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No wholesale map conversion, no rollback by mutating old readers, no replacement of existing incremental invalidation engine.

## Detailed implementation contract

### Distinguish copies from handles

A clone in session.rs can be an inexpensive Arc handle, a persistent map root, a sharded container with local copy-on-write, or a complete entry/deep payload copy. Do not optimize by grep count. The existing [QueryScheduler](../../../../telos-semantic/src/db/scheduler.rs) is small and exposes enqueue/pop/clear; db/mod.rs snapshots it conditionally through scheduler_mut. The presence of a clone does not show that production one-body edits exercise it. opt.semantic.retained-session-delta-floor owns the retained-session floor and opt.compile.scheduler-delta-journal the scheduler-specific census/journal.

### Patch A — per-root attribution sheet

Populate at implementation HEAD with concrete type, clone cost, frequency, ownership, mutated fraction and reader lifetime.

| Root family | Starting source seam | Likely candidate strategy (verify) |
|---|---|---|
| Type/static store | session.rs update entry | Preserve frozen backing/overlay; avoid global relocation |
| Declaration structure/signature fingerprints | session.rs update and signature comparison | Changed module shard or per-key delta |
| Alias source/reverse/contract | session.rs alias handling | Per-key edge update |
| Generic header dependencies/reverse | session.rs header publication | Local edge delta |
| Resolved imports | session.rs import products | Changed module replacement |
| Lifecycle fields and diagnostics | session.rs publication | Retire/replace affected entries |
| Query scheduler | db/mod.rs scheduler_mut | Journal only if production hotspot |

Record separate timings for snapshot acquisition, transaction entry, diff computation, provider execution, publication/freeze and old snapshot retirement. Track entries traversed/copied and allocated bytes per root; distinguish shared handle clone from deep copy. Existing canonical products and dependency graph must remain authoritative.

### Patch B — local mutation and retirement

```rust
struct RevisionChangeSet {
    changed_modules: ModuleSet,
    changed_declarations: DeclarationSet,
    changed_callables: CallableSet,
    changed_buckets: BucketSet,
    retired_products: QueryKeySet,
}
```

Reuse the existing contribution delta rather than introducing another change detector. For each product family define insertion, replacement, deletion, readdition, no-op and rollback. Reverse dependency edges must be removed when their source changes or retires. Diagnostic replacement is scoped to its owning product/module; stale errors from deleted declarations cannot survive. Compute fingerprints from actual changed authority rather than comparing entire maps if the change set is complete.

Prefer a per-key journal for dense mutable state with short transactions, immutable shared shards for large published module data, and existing persistent maps where read/update tradeoffs justify them. A previous snapshot may outlive the update; it must never observe speculative writes.

### Patch C — conditional scheduler journal

First trace actual scheduler_mut callers and transaction frequency. If exercised materially, restrict mutable access to journal-aware operations. Inverse operations restore membership, ordering and any dedup state; clear requires a bounded ownership strategy rather than accidentally recording full history for every enqueue. Nested/failed transactions must restore the exact previous logical queue and dependency graph. If scheduler snapshots are immaterial, document the evidence under opt.compile.scheduler-delta-journal and focus on dominant roots instead.

### Patch D — publication and lifetime verification

| Scenario | Required invariant |
|---|---|
| Old reader held over successful edit | Old semantic products unchanged |
| Cancellation/failure after each mutation stage | No partially published root; rollback restores graph and diagnostics |
| Delete then readd module | No stale reverse edges or duplicate authority |
| Signature edit / body-only edit | Correct dependent invalidation, unaffected providers not run |
| Repeat edit/revert with history retained | Predictable retained memory, no orphaned generations |
| Cold rebuild after edit | Equivalent canonical output |

Use fixed one-body edits over increasing workspace sizes; report copy/scan counts for optimized roots and unrelated workspace size, including source diff and mandatory validation separately. Use a second matrix with fixed workspace but increasing retained revision history. Track old reader lifetime, peak RSS, retained bytes after drop, and ordinary lookup overhead. A successful local root migration is not complete opt.semantic.retained-session-delta-floor if another dominant global floor remains; name and rank residual roots.

## Verification and acceptance

- [ ] Fixed one-body change with growing unrelated modules: optimized root has no full-entry scan/copy, recorded provider counts and copied entries stay local.
- [ ] Held previous snapshot, failpoints, deletion/readdition, cancellation, diagnostic retirement and cold/warm canonical parity.
- [ ] Track peak and retained RSS over repeated edit/revert; distinguish cheap root handles from deep copies and avoid regression in normal reads.
- [ ] Defer unmeasured/immaterial roots with evidence; no false closure of opt.semantic.retained-session-delta-floor based on scheduler alone.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
