# SCN-012 — Finish finite iteration grant and static budget boundary

Priority: **P0 correctness**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001, 011; coordinate 008  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SBUD-009-finite-grants-and-static-budget-boundary](../../semantic-analysis-budget-optimization/tickets/SBUD-009-finite-grants-and-static-budget-boundary.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

FiniteGrantKey and shared idempotent grant ledger are already implemented. Remaining task is certification of all paths, checked arithmetic and ownership; insertion before a failed checked grant warrants inspection. Static guest execution fuel is a separate authority.

## Source anchors

`telos-semantic/src/checker/context.rs::grant_finite_iteration_steps`; `checker/statement.rs`; `types/outcome.rs`; `static_eval/machine.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Verify grant identity across probes, nested iteration paths, callable identity and final pass; ensure ledger insertion and quota mutation atomic on failure. Inventory grant_steps callers and eliminate detached or duplicate authority. Decide same-key different-extent handling explicitly (fail closed or exact certified identity). Preserve static evaluator logical fuel/allocation replay; do not transfer semantic memo accounting to guest evaluation.

## Invariants and acceptance

Repeated/nested probe grant once, distinct extent/path separate or rejected, overflow and failed grant leaves no false success, cancel/retry semantics explicit, static fuel replay unchanged. Close SBUD-009 only with full criteria.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
