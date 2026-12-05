# SCN-009 — Extend definitive relation memo across top-level calls within exact authority

Priority: **P1 semantic; enables 010**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-003-relation-context-memoization](../../semantic-compilation-optimization/tickets/SCO-003-relation-context-memoization.md)
- [SCO-004-borrowed-relation-views-and-scratch-elision](../../semantic-compilation-optimization/tickets/SCO-004-borrowed-relation-views-and-scratch-elision.md)
- [SBUD-006-inference-relation-projection-proof-work](../../semantic-analysis-budget-optimization/tickets/SBUD-006-inference-relation-projection-proof-work.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

check_subtype_bounded constructs RelationMemo::new per call. Recursive diamond reuse exists, but repeated top-level checks in flow/inference pay the same proof work again.

## Source anchors

`telos-semantic/src/types/relation.rs::check_subtype_bounded`; `checker/context.rs::CheckerControl`; `checker/inference.rs`; `checker/flow/transfer.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Split active recursion stack from completed definitive cache. Scope cache to one callable/query and exact store lineage, hierarchy and relevant assumptions/evidence generations; if authority changes invalidate or miss. Include relation mode/direction; canonical IDs alone are not portable. Do not reuse in-progress/blocked/dynamic/operational/nondefinitive outcomes, or skip cancellation/depth/local cap semantics. Preserve current budget authority: charge real lookups and computation, no fresh budget; check cancellation even on hits. Bound entries/bytes, record duplicate pairs, hits and evictions. Keep independent standalone API for callers without scoped authority.

## Invariants and acceptance

Repeated top-level diamond checks hit, changed hierarchy/evidence miss, recursion isolated, definitive refutation retains explanation, cancellation and tiny budgets preserve terminal results; measure hit rate and peak entries. No global cache.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
