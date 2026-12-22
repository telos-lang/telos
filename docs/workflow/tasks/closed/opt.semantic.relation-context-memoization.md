---
ticket_code: T0118
---

# opt.semantic.relation-context-memoization — Add query-local memoization for definitive type-relation outcomes

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Budget sibling: [opt.semantic.inference-relation-projection-proof-work](../open/opt.semantic.inference-relation-projection-proof-work.md)  
Primary sources: `types/relation.rs`, `types/outcome.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Recursive top-level memo is structurally implemented; each check_subtype_bounded creates a fresh memo. The new task owns safe broader scope, not redo of recursive memo. Residual execution/qualification: [opt.semantic.definitive-relation-scope](opt.semantic.definitive-relation-scope.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified behavior

Relation recursion uses a fresh active `visited` set per top-level relation and removes the pair when complete. It prevents cycles but does not reuse completed proofs.

## Initial memo

```rust
enum RelationMemo {
    InProgress,
    Proven,
    Refuted(RelationFailureCompact),
}
```

Cache only definitive canonical outcomes initially.

Do not cache:
- Blocked;
- DynamicBoundary;
- Cancelled;
- BudgetExceeded;
- InternalFailure.

This matches opt.semantic.inference-relation-projection-proof-work's requirement not to turn blocked/resource states into durable negatives.

## Key

Canonical operands + exact relation mode/flags. If proof/hierarchy authority can differ inside the scope, include its immutable identity or keep the context inside one frozen checker/provider scope.

## Algorithm

Absent -> insert InProgress -> compute.

Proven/Refuted -> replace with definitive entry.

Any other terminal -> remove InProgress and return uncached.

InProgress hit preserves existing recursive-fixpoint behavior.

## Budget contract

Memo hits should not re-charge recursive relation work that is not performed. The memo lookup itself may have a small explicit work charge only if opt.semantic.work-attribution-and-budget-diagnostics policy chooses to account for it; do not independently invent weighting in this ticket.

Cancellation/budget must never leave a completed semantic entry.

## Integration

Retain one RelationContext across repeated inference bound checks/provider operations where semantic authority is immutable.

## Tests/metrics

Repeated proven/refuted pair, shared DAG, recursion, blocked/dynamic, cancellation, budget, relation-mode separation, inference reuse.

Counters: requests, hit/miss/in-progress, definitive inserts, uncached terminal outcomes, peak entries, unique computations.

## Closure

Cost scales with unique definitive canonical pair/mode computations within the context, with exact resource/terminal semantics preserved.

## Follow-up implementation detail (2026-12-05)

Scope completed relation cache under exact dependency recorder or replay tracked reads; equal operands alone insufficient. See [opt.semantic.definitive-relation-scope](opt.semantic.definitive-relation-scope.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
