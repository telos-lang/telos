---
ticket_code: T0131
---

# opt.semantic.semantic-db-transaction-delta-journal — Remove whole scheduler/dirty-set snapshots from SemanticDb transaction setup

Priority: **P1**  
State: **PARTIAL / scheduler snapshot remains**  
Parent: [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)  
Primary source: `telos-semantic/src/db/mod.rs`, `db/scheduler.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Current journal uses dirty membership deltas and mem::take revision sets. scheduler_mut still clones the queue on first mutation. Implement only residual scheduler delta journal. Residual execution/qualification: [opt.compile.scheduler-delta-journal](opt.compile.scheduler-delta-journal.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified source behavior

`SemanticDbUndoJournal` already records per-key old state for:

- query states;
- query keys by module;
- products;
- callable body source;
- last-known-good products.

At transaction start, however, `SemanticDbUndoJournal::new` performs:

```rust
let scheduler = db.scheduler.clone();
...
dirty_current: db.dirty_current.clone(),
...
scheduler,
```

Rollback restores those whole snapshots.

The perf framework already records `SemanticDbSchedulerSnapshotEntries`, confirming scheduler snapshot volume is observable.

## Problem

A tiny semantic edit pays transaction setup proportional to the number of currently scheduled and dirty keys, even if the update changes only a few memberships.

This is an update-level cost floor independent of provider locality.

## Goal

Extend the per-key undo-journal model to set membership.

Example:

```rust
struct MembershipUndo {
    key: QueryKey,
    was_present: bool,
}
```

or two maps/sets:

- scheduler membership previous state;
- dirty_current previous state.

Record previous membership once per key on first transactional mutation.

## Scheduler mutation audit

Before implementation, enumerate all scheduler operations during an open transaction:

- schedule/insert;
- pop/remove;
- explicit remove;
- clear;
- replacement/requeue paths.

A `clear` of a large scheduler can itself require proportional undo. Options:

- log drained keys;
- retain snapshot only for rare clear path;
- restructure clear semantics.

Do not optimize common insert/remove while making clear rollback incorrect.

## Dirty-current mutation audit

Likewise locate:

- insert dirty;
- remove/clear on validation/publication;
- revision transition behavior.

Record first previous membership per key.

## Interaction with pop_next

If `pop_next` removes a scheduled key during a transaction, rollback must restore it at the correct deterministic QueryKey ordering. Because scheduler is BTreeSet-based, restoring membership is sufficient for order.

## Commit

Successful commit discards membership undo records. No copy of unchanged scheduler/dirty state is retained.

## Alternative persistent-root design

A persistent set root could make transaction snapshots O(1) via root clone. Do not introduce a new persistent collection solely for this ticket unless:

- dependency already exists;
- mutation performance is acceptable;
- it simplifies rather than complicates QueryScheduler.

Delta undo is the default recommendation because the database already uses it elsewhere.

## Tests

- transaction with no scheduler/dirty changes -> zero membership undo;
- schedule new key then rollback;
- remove/pop existing key then rollback;
- multiple mutations same key record old state once;
- clear path rollback;
- dirty insert/remove rollback;
- mixed query/product/scheduler rollback;
- cancellation during update;
- successful commit retains mutations;
- large scheduler + one changed key setup work approximately constant.

## Metrics

- scheduler full-snapshot entries;
- dirty full-snapshot entries;
- scheduler membership undo entries;
- dirty membership undo entries;
- transaction setup allocations/time.

## Closure

Normal transaction start must not clone scheduler or dirty_current. Work should scale with membership mutations made during the transaction while preserving exact rollback and deterministic scheduler behavior.

## Follow-up implementation detail (2026-12-05)

Scheduler clone is conditional on production use; session.rs has no scheduler_mut invocation in the inspected snapshot. Audit actual retained roots independently. See [opt.semantic.retained-session-delta-floor](opt.semantic.retained-session-delta-floor.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.
