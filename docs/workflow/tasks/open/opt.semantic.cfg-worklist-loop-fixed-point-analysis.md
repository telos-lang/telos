---
ticket_code: T0081
---

# opt.semantic.cfg-worklist-loop-fixed-point-analysis — Replace whole-loop source replay with executable CFG dirty-worklist fixed points

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/checker/flow/worklist.rs::solve_graph_with_transfers and graph.rs::ExecutableFlowAttachment exist; loop header solving still invokes probe_iteration.

**Remaining** Connect graph transfers to production loop analysis without whole-source probe replay. Compare scanner-shaped loops, control exits and retained/cold publication, including cancellation.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P0–P1**  
Depends on: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.work-attribution-and-budget-diagnostics  
Coordinates: opt.semantic.probe-local-semantic-reuse, opt.semantic.flow-state-work-and-memory-accounting

## Current source reconciliation — 2026-12-06

Rank 13 adds transfer attachments keyed by `FlowNodeId`, a dirty-graph worklist with edge retraction, and a loop-header solver that skips unchanged snapshots; its focused checker suite passed 154 tests. The broader ticket remains open: the production loop path still invokes the source-level `probe_iteration` callback, and the scanner-shaped fixture, authoritative one-pass publication, and retained-session parity criteria are not established. See [Rank 13 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-13-opt.semantic.flow-transfer-identity-and-cfg-dirty-worklist.md), [opt.semantic.flow-transfer-identity](../closed/opt.semantic.flow-transfer-identity.md), and [opt.semantic.cfg-dirty-worklist](../closed/opt.semantic.cfg-dirty-worklist.md).

## Objective

Make cyclic flow convergence reprocess only transfer units whose abstract input changed, instead of recursively re-running the entire loop's source semantic analysis on every fixed-point round.

## Verified current behavior

`checker/loop_analysis.rs::solve_loop_header` repeatedly invokes a source-level callback.

For ordinary `while`, the callback:

- re-analyzes condition expression;
- computes condition split;
- analyzes body;
- records breaks/continues/backedges.

`for` and `while let` follow the same architecture.

Nested loops therefore re-enter their own solvers during outer probes.

## Existing graph substrate

`checker/flow/graph.rs::FlowGraph` already owns topology:

- Entry/Exit;
- Statement;
- BranchCondition;
- LoopHeader;
- Join;
- Throw/Unreachable;
- BackEdge/Break/Continue/Return/Throw edges.

Reuse it.

### Important limitation

The current graph is **not** an executable transfer graph.

A node stores graph kind/range/edge IDs. It does not contain a reusable semantic transfer closure/payload and does not provide a complete stable mapping from every nested flow node to the source AST operation needed for checker execution.

Therefore the first implementation step is an attachment layer, conceptually:

~~~text
FlowNodeId
  -> FlowTransferSource
       Statement source identity / expression source identity / synthetic join
~~~

Do not create a second CFG solely to solve this.

## Target solver

Conceptual form:

~~~text
initialize entry state
enqueue entry successors

while node = worklist.pop():
    input = join/preprocess predecessor outputs

    if node is loop header:
        input = widen(preheader + backedges)

    key = input.fixpoint_key()
    if key == cached_input[node]:
        continue

    output = execute_transfer(node, input)

    if output.fixpoint_key() != cached_output[node]:
        cache input/output
        enqueue successors
~~~

The actual transfer result also needs abrupt-control lanes and operational terminal status.

## Stabilization versus publication

### Stabilization pass

May compute/cache:

- abstract flow state;
- relation/inference/projection results under exact keys;
- branch predicate transfer;
- coverage/domain facts needed for transfer.

Must not publish final:

- diagnostics;
- expression analysis rows;
- call resolutions;
- pattern-site products;
- stable derivation/explanation IDs.

### Authoritative pass

After flow input states are stable, traverse reachable source transfers once and publish final products. Reuse exact cached semantic computations when inputs match.

## Bounded relation requirement

The new transfer engine must not call current `FlowState::join_with_hierarchy` in a way that reaches the unbounded `check_knowledge_against_type`.

opt.semantic.bounded-authoritative-relation-calls/002 must provide a control-aware reconciliation path first.

## FlowGraph changes

Expected additions may include:

- stable transfer attachment/index keyed by `FlowNodeId`;
- explicit source identity for branch/loop conditions;
- efficient predecessor/successor scheduling;
- optional block grouping when one statement-node-per-source-operation is too granular.

Keep serialized/artifact CFG semantics stable unless an intentional schema change is separately approved. Transfer attachments may remain source/checker-local and need not be artifact data.

## Migration sequence

1. Add opt.semantic.work-attribution-and-budget-diagnostics metrics to legacy solver.
2. Add transfer-source mapping to existing FlowGraph.
3. Implement transfer executor for acyclic/simple nodes.
4. Implement a new worklist solver for plain `while` behind a test comparison path.
5. Add break/continue/return/throw.
6. Add `while let` and refutable pattern setup.
7. Add runtime `for`.
8. Handle finite static `for` with opt.semantic.finite-grant-certification grant semantics.
9. Remove legacy loop source replay only after parity.

## Correctness invariants

- same reachable/unreachable paths;
- same initialization states;
- same persistent binding contracts;
- same branch facts/proofs;
- same loop widening conservatism;
- same break/continue exit facts;
- same return/throw facts;
- no speculative diagnostic publication;
- operational terminals preserved.

## Performance invariants

After migration:

- unchanged input key means no transfer rerun;
- a change in one loop-carried binding should not force unrelated blocks to re-run;
- nested loops should be re-entered only when their effective input state changes;
- final publication does not repeat full stabilization work.

## Tests

- legacy-vs-worklist semantic parity on existing loop suite;
- one changing vs many unchanged bindings;
- nested loop where inner input is invariant across outer convergence;
- break/continue/return/throw;
- while-let pattern binding;
- GADT/predicate refinement in loops;
- cancellation/budget during stabilization;
- scanner regression.

## Acceptance

- Original scanner-shaped fixture completes under normal policy after required prerequisite fixes.
- Structural counters show block-local reprocessing rather than full-source replay.
- No new CFG source of truth is introduced.
- Cold and retained-session semantic products remain equivalent.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)

## Related planning proposal

[11-solve-nested-loops-by-dirty-transfer.md](../../plans/optimization/compiler/incremental/11-solve-nested-loops-by-dirty-transfer.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 11 · Nested loop dirty transfers

Connect executable CFG transfers to production loop analysis, beginning with ordinary while loops. Key reuse by complete transfer inputs and static iteration path where applicable. Keep speculative effects private, solve dirty nested regions bottom-up, then perform one authoritative source traversal after convergence. Preserve explicit completion and terminal outcomes.

**Acceptance**

Compare header and edge states, narrowing/proofs, diagnostic order, identities and observations with the source-replay oracle. Cover nested break/continue, disappearing backedges, poison joins, return/throw, cancellation and exhaustion. Stable equal inner inputs must avoid depth-multiplied source callbacks.

[Planning record](../../plans/optimization/compiler/incremental/11-solve-nested-loops-by-dirty-transfer.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/11-solve-nested-loops-by-dirty-transfer.md)

Source entry points to recheck

- [telos-semantic/src/checker/flow/worklist.rs](../../../../telos-semantic/src/checker/flow/worklist.rs)
- [telos-semantic/src/checker/flow/graph.rs](../../../../telos-semantic/src/checker/flow/graph.rs)
- [telos-semantic/src/checker/loop_analysis.rs](../../../../telos-semantic/src/checker/loop_analysis.rs)
- [telos-semantic/src/checker/expression.rs](../../../../telos-semantic/src/checker/expression.rs)
- [telos-semantic/src/checker/statement.rs](../../../../telos-semantic/src/checker/statement.rs)
