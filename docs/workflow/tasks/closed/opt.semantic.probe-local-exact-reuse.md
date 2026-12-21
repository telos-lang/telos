---
ticket_code: T0099
---

# opt.semantic.probe-local-exact-reuse — Reintroduce sound probe-local semantic helper reuse

Priority: **P0/P1 flow**  
State: **CLOSED / FOCUSED_TESTED — [rank 14 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-14-opt.semantic.probe-local-exact-reuse.md)**\
Dependencies: 007, 009; 008 for transfer integration  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.probe-local-semantic-reuse](../open/opt.semantic.probe-local-semantic-reuse.md)
- [opt.semantic.substitution-and-projection-rewrite-memoization](opt.semantic.substitution-and-projection-rewrite-memoization.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Whole-region probe cache was disabled because counts of rigids/constraints/scopes were not semantic identity. Current control.rs deliberately reanalyzes the region. Re-enabling that key is a correctness regression.

## Source anchors

`telos-semantic/src/checker/control.rs::analyze_executable_region`; `checker/context.rs::run_flow_probe`; `types/substitution.rs`; `checker/call.rs`; `generic_evidence.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Start with exact relation results from 009 and substitution/rewrite results scoped to an immutable substitution identity and store/arena context. Then add transfer-specific helper keys from actual consumed semantic inputs: receiver/argument knowledge, expected type, local binding versions, generic/constraint evidence, candidate authority, phase and branch proofs. Reuse semantic helper outputs only, never speculative published diagnostics, expression IDs or flow effects. Use bounded per-callable storage and reconstruct authoritative products in final pass. Prefer exact dependencies or interned environment identity to ad hoc whole-region fingerprints; no counts-only keys.

## Invariants and acceptance

Same inputs hit; equal counts with different generic evidence, receiver, scope, expected type, mutable binding versions or candidates miss. Source/diagnostic publication exactly once; failure/blocked/cancelled not cached as proofs. Demonstrate saved work independently of 008.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Reuse boundaries and dependency replay

The disabled whole-block cache in [control.rs](../../../../telos-semantic/src/checker/control.rs) is a regression test, not a template. A source operation can run under same local count but different binding types, expected type, trait constraints, receiver authority or static phase. Use exact immutable environment handle (with equality/identity proof) plus operation kind/inputs. For substitution, scope by canonical substitution map identity, store and projection assumptions; store only outputs that remain valid for the arena lifetime. For candidate lookup, require opt.semantic.open-world-candidate-buckets-style complete read authority if reuse crosses dependency recorder.

| Reusable candidate | Not reusable as-is |
|---|---|
| Definitive relation result under opt.semantic.definitive-relation-scope contract | InProgress/blocked/resource-terminal result |
| Pure type substitution in same immutable authority | Allocated expression IDs and local binding IDs |
| Candidate recipe with exact inputs/dependencies | Speculative diagnostics and witness publication |
| Normalized immutable type/row product | Entire region output keyed by environment counts |

Every cache hit must reproduce semantic dependency recording and budget/cancellation checks where appropriate. Separate immutable recipe from side effects; final authoritative pass replays effects only through standard checker publication. Add a collision/equal-count regression, stale branch-local proof, different receiver/projection mode and scope-exit test. Implement one helper at a time; if transfer-level cache yields no net win, retain only proven pure helper caches. Coordinate opt.semantic.cfg-dirty-worklist final-pass counters to avoid double-counting savings.
