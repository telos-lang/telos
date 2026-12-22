---
ticket_code: T0102
---

# opt.compile.scheduler-delta-journal — Remove transactional whole QueryScheduler snapshots

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/db/mod.rs::scheduler_mut clones the scheduler on first transactional access. Its callers found under telos-semantic/src are transaction tests.

**Remaining** Census transactional scheduler callers outside tests. If activated, compare enqueue/pop/clear rollback to a snapshot oracle and count copied entries for one mutation in a large queue.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P1 retained session, conditional on production activation**  
Dependencies: 001A; production caller census  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.semantic-db-transaction-delta-journal](../open/opt.semantic.semantic-db-transaction-delta-journal.md)
- [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

db/mod.rs::scheduler_mut lazily clones the complete BTreeSet<QueryKey> on first mutation. Other dirty membership and revision sets already use delta undo or mem::take. O(queue size) copy is residual, not all queries necessarily.

## Source anchors

`telos-semantic/src/db/mod.rs::SemanticDbUndoJournal/scheduler_mut`; `db/scheduler.rs::QueryScheduler`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Move transactional membership bookkeeping into scheduler or expose journal-aware enqueue/pop/clear APIs, remove unrestricted mutable access that bypasses journal. Record successful first changes or ordered inverse operations; duplicate enqueue no-op, pop and reinsert restore original order. Treat clear as explicit bulk work, avoid artificial global copy for empty/small edits; use BTreeSet::pop_first where compatible. Commit discards journal, rollback restores exact queue. Preserve failpoints and transaction nonnesting. Inspect other per-module set clone costs separately, not a rewrite of existing delta journal.

## Invariants and acceptance

Random operation sequence vs snapshot oracle, enqueue/pop/clear rollback/commit, failpoint after revision begin, queue ordering parity. Large queue + one mutation yields O(1) journal entries and zero full snapshot entries; measure actual queue size and time.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Activation gate and concrete journal model

The lazy clone is at [SemanticDb::scheduler_mut](../../../../telos-semantic/src/db/mod.rs); [QueryScheduler](../../../../telos-semantic/src/db/scheduler.rs) is only a BTreeSet wrapper. In the audited session.rs there are no scheduler_mut calls, and db/mod.rs uses it in transaction tests. Do a repository-wide caller census before prioritizing this as a hot retained-edit defect. If no production transactional caller exists, prefer a small encapsulation fix or explicitly defer the optimization; do not claim current runtime savings. The main retained-session cost may be opt.semantic.retained-session-delta-floor instead.

Use an ordered inverse log or first-touch prior membership, not both. For first-touch: capture whether key existed at transaction start before its first mutation; restore that membership on rollback. Enqueue existing key is no-op; pop records original membership; clear records each removed key only if not already touched. Reinsert/pop sequences restore the original state even if intermediate keys are reused. Avoid unbounded journal growth from repeated same-key mutations. Ensure rollback bypasses journaling, commit drops undo, and no mutable scheduler accessor bypasses the transaction. Add failpoint tests for partial clear/pop and empty queue. A clear of N members inherently touches N; assert delta complexity for a single mutation only. Compare actual cloned entry counts and allocations, not just structural operation count.
