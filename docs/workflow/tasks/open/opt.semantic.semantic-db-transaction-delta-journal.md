---
ticket_code: T0131
---

# opt.semantic.semantic-db-transaction-delta-journal — Remove whole scheduler/dirty-set snapshots from SemanticDb transaction setup

Priority: **P1**  
State: **OPEN**
Parent: [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)  
Primary source: `telos-semantic/src/db/mod.rs`, `db/scheduler.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability.

## Historical baseline and source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Current journal uses dirty membership deltas and mem::take revision sets. scheduler_mut still clones the queue on first mutation. Implement only residual scheduler delta journal. Residual execution/qualification: [opt.compile.scheduler-delta-journal](../planned/opt.compile.scheduler-delta-journal.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified source behavior

`SemanticDbUndoJournal` already records per-key old state for:

- query states;
- query keys by module;
- products;
- callable body source;
- last-known-good products.

At the historical baseline, `SemanticDbUndoJournal::new` performed:

```rust
let scheduler = db.scheduler.clone();
...
dirty_current: db.dirty_current.clone(),
...
scheduler,
```

The historical implementation restored those whole snapshots. Current rollback restores dirty memberships from `dirty_current_undo` and restores the optional scheduler snapshot if it was taken.

The current implementation instead records dirty membership on first touch and takes the scheduler snapshot lazily in `SemanticDb::scheduler_mut`. The perf framework already records `SemanticDbSchedulerSnapshotEntries`, confirming scheduler snapshot volume is observable.

## Historical problem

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

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Dirty membership uses first-touch undo; scheduler_mut still lazily clones the queue. The production caller census determines whether a scheduler delta change has measurable value. Avoid repeating the dirty-set conversion.

Source anchors: `telos-semantic/src/db/mod.rs::SemanticDbUndoJournal, clear_dirty_current, scheduler_mut`; `telos-semantic/src/db/scheduler.rs::QueryScheduler`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)

## Related planning proposal

[20-publish-observations-once-and-journal-edge-deltas.md](../../plans/optimization/compiler/incremental/20-publish-observations-once-and-journal-edge-deltas.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 20 · Observation publication and reverse-edge journals

Carry one ordered observation batch through validation and normalized installation without changing live publication authority. Attribute every post-checker stage. Journal reverse membership deltas only if measured fan-in costs justify it; preserve absent versus empty entries, removal before recompute, self edges and rollback.

**Acceptance**

Compare publication, first error, cancellation and commit/rollback with the existing path. At fan-in 1/64/1,024/16,384 edit one consumer and require no copies of untouched dependents; change the producer and verify complete invalidation. Ship batch handling first and remeasure before edge journaling.

[Planning record](../../plans/optimization/compiler/incremental/20-publish-observations-once-and-journal-edge-deltas.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/20-publish-observations-once-and-journal-edge-deltas.md)

Source entry points to recheck

- [telos-semantic/src/db/dependency.rs](../../../../telos-semantic/src/db/dependency.rs)
- [telos-semantic/src/db/mod.rs](../../../../telos-semantic/src/db/mod.rs)
- [telos-semantic/src/db/query.rs](../../../../telos-semantic/src/db/query.rs)
