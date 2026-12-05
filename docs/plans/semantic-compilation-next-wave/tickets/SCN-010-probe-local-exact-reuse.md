# SCN-010 — Reintroduce sound probe-local semantic helper reuse

Priority: **P0/P1 flow**  
State: **PLANNED / not implemented by this program**  
Dependencies: 007, 009; 008 for transfer integration  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SBUD-005-probe-local-semantic-reuse](../../semantic-analysis-budget-optimization/tickets/SBUD-005-probe-local-semantic-reuse.md)
- [SCO-007-substitution-and-projection-rewrite-memoization](../../semantic-compilation-optimization/tickets/SCO-007-substitution-and-projection-rewrite-memoization.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Whole-region probe cache was disabled because counts of rigids/constraints/scopes were not semantic identity. Current control.rs deliberately reanalyzes the region. Re-enabling that key is a correctness regression.

## Source anchors

`telos-semantic/src/checker/control.rs::analyze_executable_region`; `checker/context.rs::run_flow_probe`; `types/substitution.rs`; `checker/call.rs`; `generic_evidence.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Start with exact relation results from 009 and substitution/rewrite results scoped to an immutable substitution identity and store/arena context. Then add transfer-specific helper keys from actual consumed semantic inputs: receiver/argument knowledge, expected type, local binding versions, generic/constraint evidence, candidate authority, phase and branch proofs. Reuse semantic helper outputs only, never speculative published diagnostics, expression IDs or flow effects. Use bounded per-callable storage and reconstruct authoritative products in final pass. Prefer exact dependencies or interned environment identity to ad hoc whole-region fingerprints; no counts-only keys.

## Invariants and acceptance

Same inputs hit; equal counts with different generic evidence, receiver, scope, expected type, mutable binding versions or candidates miss. Source/diagnostic publication exactly once; failure/blocked/cancelled not cached as proofs. Demonstrate saved work independently of 008.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
