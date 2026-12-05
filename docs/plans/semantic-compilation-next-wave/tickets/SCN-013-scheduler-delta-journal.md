# SCN-013 — Remove transactional whole QueryScheduler snapshots

Priority: **P1 retained session**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-016-semantic-db-transaction-delta-journal](../../semantic-compilation-optimization/tickets/SCO-016-semantic-db-transaction-delta-journal.md)
- [OPT-005-compiler-incremental-query-locality](../../optimization/tickets/OPT-005-compiler-incremental-query-locality.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

db/mod.rs::scheduler_mut lazily clones the complete BTreeSet<QueryKey> on first mutation. Other dirty membership and revision sets already use delta undo or mem::take. O(queue size) copy is residual, not all queries necessarily.

## Source anchors

`telos-semantic/src/db/mod.rs::SemanticDbUndoJournal/scheduler_mut`; `db/scheduler.rs::QueryScheduler`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Move transactional membership bookkeeping into scheduler or expose journal-aware enqueue/pop/clear APIs, remove unrestricted mutable access that bypasses journal. Record successful first changes or ordered inverse operations; duplicate enqueue no-op, pop and reinsert restore original order. Treat clear as explicit bulk work, avoid artificial global copy for empty/small edits; use BTreeSet::pop_first where compatible. Commit discards journal, rollback restores exact queue. Preserve failpoints and transaction nonnesting. Inspect other per-module set clone costs separately, not a rewrite of existing delta journal.

## Invariants and acceptance

Random operation sequence vs snapshot oracle, enqueue/pop/clear rollback/commit, failpoint after revision begin, queue ordering parity. Large queue + one mutation yields O(1) journal entries and zero full snapshot entries; measure actual queue size and time.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
