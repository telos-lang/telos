# SCN-008 — Implement executable dirty CFG fixed-point solver

Priority: **P0 cold/changed body**  
State: **PLANNED / not implemented by this program**  
Dependencies: 007, 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SBUD-004-cfg-worklist-loop-fixed-point-analysis](../../semantic-analysis-budget-optimization/tickets/SBUD-004-cfg-worklist-loop-fixed-point-analysis.md)
- [SBUD-008-flow-state-work-and-memory-accounting](../../semantic-analysis-budget-optimization/tickets/SBUD-008-flow-state-work-and-memory-accounting.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

solve_loop_header_with_limit invokes run_flow_probe and a whole source callback for each of up to 8 iterations plus a final weakening probe. Nested source replay multiplies semantic work.

## Source anchors

`telos-semantic/src/checker/loop_analysis.rs`; `flow/{graph,state,transfer}.rs`; `checker/{statement,expression,control,context}.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Implement per-node incoming/outgoing abstract states, deterministic dirty queue and dedup bitset. Join only live predecessor lanes; widen loop headers with existing lattice rules and bounded iterations. Compare exact flow inputs, eventually project to proven read sets (not a guessed subset). Enqueue successors only on changed output; handle break/continue/return/throw independently. Execute simple while first with test-only legacy oracle, then while-let, runtime for, nested and finite static for (coordinate 012). Maintain shared control for all transfer and structural join work; do not publish speculative semantic rows. Final authoritative pass uses stabilized inputs, reconstructs diagnostics/IDs, consumes only exact reusable helper results (009/010). Delete legacy replay for supported paths only after full parity.

## Invariants and acceptance

Legacy-vs-new differential flow facts, initialization, branch proofs, return/throw, exhaustion and unreachable behavior. Stable unrelated inner loop not reentered when effective inputs unchanged; localized node change avoids unrelated transfer; unsplit scanner under normal policy; no extra quota grants. Record transfer executions and replay avoided.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
