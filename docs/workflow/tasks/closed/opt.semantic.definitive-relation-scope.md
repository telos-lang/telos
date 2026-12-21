---
ticket_code: T0098
---

# opt.semantic.definitive-relation-scope — Extend definitive relation memo across top-level calls within exact authority

Priority: **P1 semantic; enables 010**  
State: **CLOSED / FOCUSED_TESTED — [rank 12 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-12-opt.semantic.definitive-relation-scope.md)**\
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.relation-context-memoization](opt.semantic.relation-context-memoization.md)
- [opt.semantic.borrowed-relation-views-and-scratch-elision](opt.semantic.borrowed-relation-views-and-scratch-elision.md)
- [opt.semantic.inference-relation-projection-proof-work](../open/opt.semantic.inference-relation-projection-proof-work.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

check_subtype_bounded constructs RelationMemo::new per call. Recursive diamond reuse exists, but repeated top-level checks in flow/inference pay the same proof work again.

## Source anchors

`telos-semantic/src/types/relation.rs::check_subtype_bounded`; `checker/context.rs::CheckerControl`; `checker/inference.rs`; `checker/flow/transfer.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Split active recursion stack from completed definitive cache. Scope cache to one callable/query and exact store lineage, hierarchy and relevant assumptions/evidence generations; if authority changes invalidate or miss. Include relation mode/direction; canonical IDs alone are not portable. Do not reuse in-progress/blocked/dynamic/operational/nondefinitive outcomes, or skip cancellation/depth/local cap semantics. Preserve current budget authority: charge real lookups and computation, no fresh budget; check cancellation even on hits. Bound entries/bytes, record duplicate pairs, hits and evictions. Keep independent standalone API for callers without scoped authority.

## Invariants and acceptance

Repeated top-level diamond checks hit, changed hierarchy/evidence miss, recursion isolated, definitive refutation retains explanation, cancellation and tiny budgets preserve terminal results; measure hit rate and peak entries. No global cache.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Scope and key design

[relation.rs](../../../../telos-semantic/src/types/relation.rs) currently creates a memo per bounded relation call. Keep that recursion memo (InProgress is not reusable proof); layer completed definitive entries only within explicit immutable semantic authority. Define the key with relation kind, direction, normalized operand IDs, exact TypeStore identity/overlay validity, hierarchy/resolver authority, rigid/generic assumptions, and any mode flags affecting semantics. If tracking resolvers observe dependencies, replay the exact recorded dependency reads on a hit or scope reuse within the same dependency recorder and prove completeness; otherwise caching can make opt.semantic.callable-body-evidence unsound. Do not use a mutable generation integer unless all relevant mutations advance it.

Use per-query bounded storage with byte/entry limit; admission only for Proven and definitively Refuted results independent of recursion context. Refutation payload must preserve diagnostic explanation and evidence if caller consumes it. Do not cache a successful subproof depending on a provisional recursion assumption without independently established soundness. Check cancellation and charge lookup work on hit; preserve max-depth semantics of authoritative calls, avoid reusing an answer that would violate a stricter local constraint policy. Distinguish physical work budget from guest logical replay.

Patch in a single repeated-call site first, e.g. flow join or inference bounds. Compare cached/uncached differential including different assumptions with identical operands, store forks with reused IDs, hierarchy changes, failed constraints and recursive diamonds. Count top-level duplicate pairs and saved relation node visits; if hit rate is low, keep narrow memo rather than adding global infrastructure.
