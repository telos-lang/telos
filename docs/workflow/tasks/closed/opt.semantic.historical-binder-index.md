---
ticket_code: T0107
---

# opt.semantic.historical-binder-index — Index historical type-parameter semantic identity

Priority: **P1 generic/incremental**  
State: **CLOSED / FOCUSED_TESTED — [rank 2 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-02-opt.semantic.historical-binder-index.md)**\
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.type-parameter-history-index](opt.semantic.type-parameter-history-index.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

intern_type_parameter scans all historical IDs when current owner/index mapping does not match semantic identity. Resumption/edit-revert must reselect original ID; global scan scales with history.

## Source anchors

`telos-semantic/src/types/store.rs::intern_type_parameter/same_parameter_semantics/fork_from_baseline`; `types/overlay.rs`; `frozen prefix import`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Index by owner/index plus exact semantic key or hash bucket with equality verification against same_parameter_semantics. Exclude source range only if existing equality excludes it; preserve first historical match and current variance/source update semantics. Build frozen prefix index once, extend persistent overlay for newly allocated history; preserve clone/rollback and deterministic IDs. Do not serialize process-local hash values as artifact authority.

## Invariants and acceptance

Large history unrelated owner lookup scans only bucket, collision and edit/revert choose original ID, imported frozen prefix + overlay, variance/source update parity, rollback. Measure index bytes vs avoided scans.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Preserve canonical history behavior

In [store.rs](../../../../telos-semantic/src/types/store.rs), current owner/index lookup can miss or mismatch; historical fallback searches all parameter IDs using same_parameter_semantics. Build a derived index keyed by owner/index and semantic discriminator only if exact equality verified. Start with owner/index → ordered historical IDs (already bounds unrelated history), then optionally fingerprint within bucket when same-owner histories dominate. Preserve first matching historical ID and equality behavior; no canonical allocation reorder. Source span/variance handling must follow existing same_parameter_semantics rather than guessed exclusion.

Initialize frozen prefix index once, share immutable prefix across overlays, track new entries in overlay and transaction lifecycle. Import/admission and fork/resume must reconstruct valid index; don't serialize hash implementation details. Index can be dropped/rebuilt without changing IDs. Differential test against old linear oracle across randomized owner changes, reversion, collisions, repeated same-owner revisions, frozen/overlay forks and rollback. Measure cold new-parameter cost, edit history cost and retained index bytes. Existing historical reuse regression remains mandatory.
