---
ticket_code: T0085
---

# opt.semantic.flow-state-work-and-memory-accounting — Bound flow-state structural work and eliminate detached reconciliation

Priority: **P0–P1**  
State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)  
Depends on: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.work-attribution-and-budget-diagnostics  
Coordinates: opt.semantic.cfg-worklist-loop-fixed-point-analysis, opt.semantic.bounded-authoritative-relation-calls

## Problem

Current flow operations violate a coherent resource model in two distinct ways.

## A. Structural work is outside parent Steps

`FlowState::join_with_hierarchy`:

- filters reachable states;
- collects all binding IDs;
- collects all field IDs;
- creates temporary vectors;
- joins TypeKnowledge;
- clones binding/field state;
- intersects facts;
- joins proof state.

`widen_loop_state_with_hierarchy` clones/traverses flow maps.

`fixpoint_key` builds a semantic comparison projection.

This CPU/allocation work does not receive CheckerControl and is not represented proportionally by QueryBudget Steps.

## B. Contract reconciliation uses detached relation control

Join/widen calls `reconcile_binding_contract`, which calls the unbounded `check_knowledge_against_type`.

That wrapper starts a fresh default budget/token.

Therefore one flow operation simultaneously contains:

- structural work invisible to parent Steps;
- relation work charged to a separate pool;
- relation cancellation detached from the root token.

This must be corrected before using flow cost to calibrate the main budget.

## Phase 1 — correctness/control

After opt.semantic.bounded-authoritative-relation-calls:

- reconciliation receives caller resource control;
- relation terminal outcomes propagate out of join/widen instead of being converted to a normal BindingConsistency decision;
- parent cancellation stops reconciliation.

This may require changing flow APIs from:

~~~text
Result<FlowState, FlowInvariantFailure>
~~~

to a richer result capable of representing operational terminals, or passing terminal state through a narrow control facade. Choose a type that keeps invariant failures distinct from resource terminals.

## Phase 2 — structural instrumentation

Add counters:

- FlowJoinCalls;
- FlowStatesJoined;
- FlowBindingsVisited;
- FlowFieldsVisited;
- FlowFactsVisited;
- FlowProofEntriesVisited;
- FlowWidenCalls;
- FlowWidenBindingsVisited;
- FlowFixpointKeyBuilds;
- FlowFixpointEntriesVisited;
- estimated/full map clones.

Detailed mode attributes these by callable/loop/probe.

## Phase 3 — work reduction

After opt.semantic.cfg-worklist-loop-fixed-point-analysis provides block-local scheduling, investigate:

- reuse of predecessor key unions when topology/input key sets unchanged;
- cached `fixpoint_key` for immutable/unchanged FlowState;
- structural sharing/delta states where measured;
- avoiding full map clone for one changed binding.

Do not introduce persistent structural complexity without measured benefit.

## Resource policy decision

opt.semantic.work-attribution-and-budget-diagnostics/008 evidence should determine whether flow structural work becomes:

1. charged general hard work;
2. a dedicated flow-entry dimension;
3. a memory/entry cap plus observational CPU counters.

No arbitrary per-entry weights before profiling.

## Correctness invariants

- contract reconciliation remains mandatory;
- map iteration order does not alter result;
- proof/fact join remains conservative;
- initialization state remains correct;
- speculative probes cannot mutate final flow products;
- operational relation terminals remain distinct.

## Stress fixtures

Vary:

- 16/64/256/1024 live locals;
- branch predecessor count;
- live fields;
- proof/fact count;
- one changing binding vs many;
- nested loops.

Collect both semantic charged work and flow structural work.

## Acceptance

- No flow relation reconciliation runs under a fresh hidden budget/token.
- Parent cancellation reaches join/widen relation work.
- Structural flow cost is observable and bounded by an explicit policy.
- opt.semantic.cfg-worklist-loop-fixed-point-analysis reduces unnecessary join/widen/key work in counters.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.semantic.cfg-dirty-worklist](opt.semantic.cfg-dirty-worklist.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)
