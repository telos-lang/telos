---
ticket_code: T0097
---

# opt.semantic.cfg-dirty-worklist — Implement executable dirty CFG fixed-point solver

Priority: **P0 cold/changed body**  
State: **CLOSED / FOCUSED_TESTED — [rank 13 evidence](../../../plans/optimization/evidence/post-weave/rank-13-opt.semantic.flow-transfer-identity-and-cfg-dirty-worklist.md)**\
Dependencies: 007, 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cfg-worklist-loop-fixed-point-analysis](../open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md)
- [opt.semantic.flow-state-work-and-memory-accounting](opt.semantic.flow-state-work-and-memory-accounting.md)

[Program](../../../plans/semantic-compilation-next-wave/README.md) · [Verification](../../../plans/semantic-compilation-next-wave/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

solve_loop_header_with_limit invokes run_flow_probe and a whole source callback for each of up to 8 iterations plus a final weakening probe. Nested source replay multiplies semantic work.

## Source anchors

`telos-semantic/src/checker/loop_analysis.rs`; `flow/{graph,state,transfer}.rs`; `checker/{statement,expression,control,context}.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Implement per-node incoming/outgoing abstract states, deterministic dirty queue and dedup bitset. Join only live predecessor lanes; widen loop headers with existing lattice rules and bounded iterations. Compare exact flow inputs, eventually project to proven read sets (not a guessed subset). Enqueue successors only on changed output; handle break/continue/return/throw independently. Execute simple while first with test-only legacy oracle, then while-let, runtime for, nested and finite static for (coordinate 012). Maintain shared control for all transfer and structural join work; do not publish speculative semantic rows. Final authoritative pass uses stabilized inputs, reconstructs diagnostics/IDs, consumes only exact reusable helper results (009/010). Delete legacy replay for supported paths only after full parity.

## Invariants and acceptance

Legacy-vs-new differential flow facts, initialization, branch proofs, return/throw, exhaustion and unreachable behavior. Stable unrelated inner loop not reentered when effective inputs unchanged; localized node change avoids unrelated transfer; unsplit scanner under normal policy; no extra quota grants. Record transfer executions and replay avoided.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../../plans/semantic-compilation-next-wave/STATUS.md). Do not mark measured closure without matched release evidence.

## Operational solver design

The current [loop solver](../../../../telos-semantic/src/checker/loop_analysis.rs) has MAX_LOOP_FIXPOINT_ITERATIONS = 8; exhaustion performs another probe and weakens unstable facts. A generic queue must preserve that semantic approximation and convergence boundary, not substitute a visit-count cap. Charge queue operations, joins, transfers and widening through existing shared control. Maintain loop-header/SCC round state separately from node execution counts; consult opt.semantic.budget-dimension-ownership-and-enforcement before changing caps.

Illustrative algorithm (not production API):

~~~text
seed entry state; enqueue entry
while queue nonempty:
    check cancellation / shared work authority
    node = pop deterministic dirty node
    input = join current reachable incoming edge lanes + entry seed
    if loop header: apply existing widening policy
    if full input and immutable transfer environment unchanged: skip
    output = execute one transfer without publishing checked products
    propagate terminal status (never treat failure as unreachable)
    replace outgoing edge states, including removed/retracted lanes
    enqueue only destinations of changed lanes
on header exhaustion: weaken unstable facts using existing policy
    propagate weakening to convergence within authorized policy
run authoritative publication using stabilized inputs
~~~

Input comparison must include semantic authority and exact relevant flow state, not just current TypeId or fixpoint key unless equivalence is demonstrated. Edge state removal matters: a previously reachable break or branch can disappear. Joins must include entry and all backedges with scope filtering. Do not assume arbitrary typechecking transfers are monotone; compare outcomes against current oracle, specify conservative weakening if needed. Preserve evaluation of diagnostics for statically unreachable source according to current checker rules.

Use `run_flow_probe` as existing isolation boundary initially, but measure its cloning/setup separately; calling it for every tiny node may cost more than replay. Incremental transfer execution cannot emit permanent bindings, diagnostics, witness rows or expression IDs. Stage final checked product assembly exactly once; if final pass must re-evaluate helper, account it. Implement simple while → while-let → runtime for → nested exits → static iteration with opt.semantic.finite-grant-certification. Explicitly count fallback use. Qualification requires unsplit scanner source fixture, changed inner-loop input negative control and a case where input unchanged but environment differs. Document node visits and charged operations at widths/depths 1, 2, 4, 8, 16.
