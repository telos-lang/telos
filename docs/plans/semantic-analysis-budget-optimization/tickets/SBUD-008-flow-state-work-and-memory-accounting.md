# SBUD-008 — Account for flow-state work and temporary memory that QueryBudget.steps does not meter

Priority: **P1**  
State: OPEN / measure first  
Depends on: SBUD-003  
Coordinates: SBUD-004

## Problem

The current Steps budget meters selected semantic algorithms, but substantial flow work is uncharged.

**checker/flow/state.rs::join_with_hierarchy**:

- filters reachable states;
- builds BTreeSets of binding and field IDs;
- builds temporary vectors;
- joins TypeKnowledge across predecessors;
- clones binding/field state;
- intersects facts and joins proofs.

**widen_loop_state_with_hierarchy** clones header bindings and traverses changing bindings/fields. **fixpoint_key** projects the full flow state for convergence comparison.

These operations are executed repeatedly during loop fixed points. A function with hundreds of live bindings can consume substantial CPU/memory without a proportional increase in QueryBudget.steps.

## Goal

Make the compiler's hard resource policy cover the expensive dimensions that matter without turning every map lookup into an arbitrary weighted semantic step.

## Implementation sequence

### 1. Measure first

Add structural counters:

- FlowStateJoinCalls;
- FlowStatesJoined;
- FlowBindingsVisited;
- FlowFieldsVisited;
- FlowFact/ProofEntriesVisited;
- FlowWidenCalls;
- FlowFixpointKeyBuilds;
- FlowStateCloneEstimatedEntries;
- optional temporary allocation/bytes when reliable.

Attribute them by callable and loop in detailed mode.

### 2. Reduce repeated materialization

After SBUD-004 introduces block-local worklists:

- avoid rebuilding union sets when predecessor topology and key sets are unchanged;
- reuse fixpoint projections/keys for unchanged states;
- use structural sharing or delta state only where it does not complicate correctness;
- avoid cloning entire maps for one changed binding if profiling proves this is material.

### 3. Resource policy

Decide whether flow work belongs in:

- the general hard semantic work ledger;
- a dedicated FlowFactsVisited dimension;
- a memory/entry ceiling.

Do not double-charge the same operation in multiple hard dimensions without a clear policy.

## Correctness constraints

- FlowState equality semantics must remain independent of map iteration order.
- Contract reconciliation and causal-invalidity joins cannot be skipped.
- Version/explanation IDs remain excluded from semantic fixpoint equality where currently specified.
- Structural sharing must not allow speculative probes to mutate final states.

## Files

- **telos-semantic/src/checker/flow/state.rs**
- **telos-semantic/src/checker/loop_analysis.rs**
- **telos-semantic/src/checker/context.rs**
- **telos-semantic/src/checker/flow/graph.rs**
- **telos-observability/src/metric.rs**

## Stress fixtures

Construct loops with:

- 16/64/256/1024 live locals;
- multiple branch predecessors;
- field initialization state;
- proof/fact refinements;
- one changing binding versus many changing bindings.

Record charged semantic work, flow structural work, peak memory and wall time separately.

## Acceptance

- The hard resource model cannot be bypassed by creating a huge flow state with little charged type work.
- Flow-state work scales predictably with live-state cardinality.
- Common small loops do not incur meaningful instrumentation overhead in normal mode.
- SBUD-004 worklist improvements are visible as fewer joins/widens/key constructions.
