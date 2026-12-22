> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 11 · Stop rechecking nested loop bodies during outer flow probes

Scoped ticket [T0081](../../../../../../tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P0 for scanner and loop-heavy programs.** This advances [T0081](../../../../../../tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md) at the remaining production boundary. Existing CFG identity and queue work stays in place.

## Repeated work and the failure mode

In `telos-semantic/src/checker/flow/worklist.rs::solve_loop_header_with_limit` every changed header calls `run_flow_probe` and executes the source callback. `checker/context.rs` builds a child context with copied scopes, binding history, inference state and constraints. `checker/expression.rs` around 1554, 6657 and 6776 and `checker/statement.rs` around 625 run another real pass after solving. A reachable nest with one probe plus a real pass per level can visit the innermost body 2^depth times even with stable headers. More rounds multiply that work.

The [cold Ecom trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) records 413 loop probes and the [warm trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) records 86. These counts do not isolate nested replay or give wall time. Start with the nested source and destination loops in `examples/ecom/src/query.telos::sortOrders` and the scanner loops in `packages/cli/src/scanner.telos`.

The historical warm debug checks of [weave-composable-api](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/weave-composable-api/perf/state-warm-01.json), [cli](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/cli/perf/state-warm-01.json) and [measure](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/measure/perf/state-warm-01.json) recorded 505, 187 and 7 probes respectively. Include all three in attribution. Normalize by actual provider attempts and measure individual transfers, since [07](../../../../../../plans/optimization/compiler/incremental/07-schedule-bodies-by-observed-producers.md) can reduce the number of times a loop reaches the solver.

## What is missing

The general `solve_graph_with_transfers` is used in a test. Its attachment argument is unused. It records the first outgoing state for a node, processes only returned edges and can stop on a step limit with an ordinary result map. Feeding that map to production would lose branch information or accept incomplete convergence. `TransferInputSnapshot` covers a flow key, poison, binding types and active constraints. It is insufficient as a general certificate for reusing expression analysis across distinct lexical, proof or static-iteration contexts.

## Ordered correction

1. Instrument a stable node identity, nested depth, source-body visits, probe context bytes, transfers, edge retractions, solve rounds and real publications. Measure independent depth and body-size sweeps. Preserve the old callback path as the semantic oracle.
2. Use `FlowGraph::from_statements_with_transfers` and its existing node and loop attachments. Verify exact topology for ordinary while first. Attach condition split, binding scope, join, fallthrough, break, continue and exit semantics to their actual edges. Emit explicit unreachable states for previously active edges that disappear. Preserve loop-header widening and the current bounded exhaustion policy. Return explicit convergence or terminal status. Never treat a partial queue drain as success.
3. Evaluate a changed transfer in an isolated context. Represent all state affecting its result, including lexical identities, expected type, active proof facts and evidence, constraints, case context, static iteration path and environment versions. Keep summaries body-local. Cache only a complete equivalent transfer, including exit vector and externally visible effects on the enclosing solve. Treat unsupported effects as a reason to use the old enclosing region from entry. Keep speculative diagnostics and observations private. Respect shared checker control, rigid state and monotone interning.
4. Solve nested regions from changed incoming edges. An unchanged inner input reuses its solved exits during outer iteration. At settlement traverse source once for authoritative diagnostics, proof products, observations and stable IDs using the solved headers, without launching a new inner fixed point. Recompute on any mismatch. Preserve condition fact removal on breaks. Do not promote a speculative result into the published body.
5. Extend separately to while-let, block whileTrue and for. Static for lanes reuse source IDs across distinct paths and pass a targeted sidecar through probes. Require exact lane products and impossible-pattern diagnostics before enabling those cases.

## Acceptance

Differentially compare header and per-edge states, narrowing, exit knowledge, proof sets, diagnostic order and causes, expression and binding IDs, query edges and cold versus retained results. Include two loops with colliding ranges, disappearing backedges, poisoned joins, return and throw, nested break/continue, unreachable conditions, budget exhaustion and cancellation. In the stable-depth fixture require one authoritative publication per reachable source instance and no new inner solve for equal complete inputs. Verify growth against distinct changed transfer inputs instead of nested callback count. Time scanner, sortOrders and a straight-line control in observer-off release. Keep unsupported regions on the reference path until full parity.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Productionize the existing transfer graph incrementally. Start with ordinary `while`; do not replace all loop constructs at once. The old callback solver remains the semantic oracle for every unsupported region.

### Files and symbols

- `telos-semantic/src/checker/flow/worklist.rs`
  - `TransferInputSnapshot`
  - `solve_graph_with_transfers`
  - `solve_loop_header_with_limit`
- `telos-semantic/src/checker/flow/graph.rs`
  - `FlowGraph::from_statements_with_transfers`
- `telos-semantic/src/checker/loop_analysis.rs`
- `telos-semantic/src/checker/expression.rs`
- `telos-semantic/src/checker/statement.rs`
- existing worklist/loop semantic tests

### 1. Make solver completion explicit

Replace any API that can return a partial map as an ordinary success with:

```rust
enum FlowSolveResult<T> {
    Converged(T),
    Exhausted { partial: T, steps: u32 },
    Cancelled,
}
```

No caller may consume `Exhausted.partial` as semantic authority. Preserve the current bounded loop exhaustion diagnostic/policy.

### 2. Instrument stable node/region identities

Record per body:

- flow region/node ID;
- loop nesting depth;
- transfer executions;
- source callback/body visits;
- edge activations/retractions;
- header changes;
- solve rounds;
- authoritative final source publications.

Measure independent nesting-depth and body-size sweeps before enabling reuse.

### 3. Complete ordinary-while graph semantics first

Use `FlowGraph::from_statements_with_transfers` and its attachment information to model:

- condition evaluation and true/false split;
- lexical/binding scope entry/exit;
- continue backedge;
- break edge;
- fallthrough;
- return/throw exits;
- loop exit join.

When a previously reachable edge becomes unreachable, emit an explicit unreachable/retracted state so stale predecessor facts cannot survive.

### 4. Replace `TransferInputSnapshot` with a complete reuse key for supported transfers

For the supported ordinary-while region, capture every input that can affect a transfer:

```rust
struct TransferReuseKey {
    node: FlowNodeId,
    flow: FlowStateFingerprint,
    lexical_environment: LexicalEnvironmentVersion,
    expected_type: Option<TypeFingerprint>,
    proof_state: ProofStateFingerprint,
    constraint_state: ConstraintFingerprint,
    case_context: CaseContextFingerprint,
    static_iteration_path: StaticIterationFingerprint,
    semantic_environment: SemanticEnvironmentVersion,
}
```

Use actual existing version/fingerprint types where available. If an input cannot be represented completely, that transfer/region stays on the old callback path.

### 5. Keep speculative transfer effects private

A transfer execution used for fixed-point solving may not publish diagnostics, semantic observations, stable expression/binding IDs or query products globally.

Capture its complete exit vector and local effects in a body-local result. Unsupported side effects make the enclosing region non-cacheable.

### 6. Solve dirty nested regions bottom-up by incoming state

When an outer header changes, re-run only transfers whose complete incoming reuse key changed. If an inner region receives an identical complete key, reuse its converged exits rather than launching another inner fixed point.

Any edge retraction or context-version mismatch invalidates the affected region.

### 7. Perform one authoritative source traversal after convergence

After the flow graph converges, traverse the source once to produce final diagnostics, observations, proof products and stable IDs using the solved header/edge states.

The authoritative traversal must not recursively launch another fixed point for a nested region whose solved input matches. On mismatch, fall back to the old analysis for that enclosing region.

### 8. Expand syntax support in stages

Enable only after ordinary-while parity:

1. while-let;
2. block `whileTrue` form;
3. ordinary `for`;
4. static `for` lanes.

Static lanes require the static-iteration path in the reuse key and exact lane products/diagnostics.

### Tests and discriminator

Differentially compare old/new header states, every edge state, narrowing/proof sets, diagnostic order/cause, binding/expression identities and query observations.

Include nested break/continue, disappearing backedge, poison joins, return/throw, cancellation and exact exhaustion.

For stable equal inner inputs, increasing loop nesting depth must no longer multiply inner source callbacks exponentially; require one authoritative publication per reachable source instance plus transfer executions proportional to distinct changed inputs.
