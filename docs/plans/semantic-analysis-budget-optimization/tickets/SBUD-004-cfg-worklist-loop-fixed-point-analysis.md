# SBUD-004 — Replace whole-loop source replay with CFG dirty-worklist fixed-point analysis

Priority: **P0-P1**  
State: OPEN  
Depends on: SBUD-002, SBUD-003  
Coordinates: SBUD-005, SBUD-008

## Problem

Current loop fixed-point solving re-executes source semantic analysis rather than propagating already-formed transfer work over changed abstract states.

Key anchors:

- **checker/loop_analysis.rs:6** — MAX_LOOP_FIXPOINT_ITERATIONS = 8.
- **loop_analysis.rs:35-116** — solve_loop_header repeatedly invokes probe_iteration, joins backedges and widens the header.
- **checker/expression.rs::synthesize_while_expr** — evaluate_step re-analyzes condition and body on every probe, then performs a final real pass.
- **checker/expression.rs** while-let follows the same pattern.
- **checker/statement.rs::Statement::For** uses the same fixed-point engine.
- **checker/context.rs::run_flow_probe** isolates speculative products but shares resource control.
- **checker/flow/graph.rs** already models LoopHeader, BackEdge, Continue, Break and Join nodes.
- **checker/flow/state.rs::fixpoint_key** already removes incidental versions/explanation IDs from convergence equality.

This architecture is sound enough for publication isolation but expensive for large/nested loops.

## Target architecture

Use the existing FlowGraph as the cyclic topology and make fixed-point iteration operate on dirty flow nodes/blocks.

Each transfer unit retains:

- input FlowState key;
- output FlowState;
- semantic dependencies needed to transfer;
- successor edges.

Conceptually:

~~~text
worklist = changed entry blocks

while block = worklist.pop():
    input = join(predecessor outputs)
    input = widen_at_loop_header_if_needed(input)

    if input.fixpoint_key == cached_input:
        continue

    output = transfer(block, input)

    if output changed:
        cache output
        enqueue successors
~~~

At a loop header, join the preheader plus reachable backedges and apply existing widening semantics. Continue/break edges remain explicit CFG edges.

## Two-phase publication model

Preserve the strongest property of the current probes:

### Stabilization phase

- no final expression/call/pattern publication;
- no final diagnostics from speculative paths;
- compute stable block input/output flow states;
- reuse semantic subanalysis only under exact keys.

### Final publication phase

Traverse reachable blocks once using the stable inputs and publish canonical products. Reuse exact results from SBUD-005 when safe.

Do not publish probe-local expression IDs, binding IDs or pattern products as final authority.

## Correctness constraints

- Break/continue/return/throw reachability must match current semantics.
- Positive loop-condition facts must be discarded on break/exit exactly as current control helpers require.
- While-let and for pattern bindings remain iteration-local.
- Widening remains conservative; exhausted convergence weakens unstable facts rather than inventing precision.
- Diagnostics and lowering products from the final pass must agree with cold pre-optimization semantics.

## Implementation steps

1. Instrument existing loop probes with SBUD-003 and capture baseline.
2. Factor one explicit block-transfer interface over FlowState without changing behavior.
3. Route plain while through CFG worklist first; retain legacy solver behind a test-only comparison path during migration.
4. Add while-let, including pattern-resolution publication isolation.
5. Add runtime for.
6. Handle finite static for separately; it has exact-row semantics and SBUD-009 grant policy.
7. Remove legacy source-loop replay only after parity tests prove the new solver.

## Acceptance

- Original unsplit scanner compiles under normal policy.
- Single-loop cost grows approximately with changed block transfers, not full body re-analysis per convergence round.
- Nested loop depth does not multiply invariant semantic work by every enclosing probe count.
- Existing loop correctness tests, GADT/pattern tests and unreachable diagnostics remain identical.
- Cold and retained-session results have matching authoritative semantic fingerprints.
