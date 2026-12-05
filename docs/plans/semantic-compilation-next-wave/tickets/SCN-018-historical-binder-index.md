# SCN-018 — Index historical type-parameter semantic identity

Priority: **P1 generic/incremental**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-009-type-parameter-history-index](../../semantic-compilation-optimization/tickets/SCO-009-type-parameter-history-index.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

intern_type_parameter scans all historical IDs when current owner/index mapping does not match semantic identity. Resumption/edit-revert must reselect original ID; global scan scales with history.

## Source anchors

`telos-semantic/src/types/store.rs::intern_type_parameter/same_parameter_semantics/fork_from_baseline`; `types/overlay.rs`; `frozen prefix import`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Index by owner/index plus exact semantic key or hash bucket with equality verification against same_parameter_semantics. Exclude source range only if existing equality excludes it; preserve first historical match and current variance/source update semantics. Build frozen prefix index once, extend persistent overlay for newly allocated history; preserve clone/rollback and deterministic IDs. Do not serialize process-local hash values as artifact authority.

## Invariants and acceptance

Large history unrelated owner lookup scans only bucket, collision and edit/revert choose original ID, imported frozen prefix + overlay, variance/source update parity, rollback. Measure index bytes vs avoided scans.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
