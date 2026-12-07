---
ticket_code: T0139
---

# opt.semantic.cfg-transfer — Replace production loop source replay with semantic transfers

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **1 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L–XL**  
Expected benefit: **Very high on flow-heavy code; unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: opt.compile.qualification-baseline baseline; coordinate opt.semantic.cfg-worklist-loop-fixed-point-analysis/005; independent of persistent values.

## Existing ownership

- [opt.semantic.cfg-worklist-loop-fixed-point-analysis](../open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md)
- [opt.semantic.probe-local-semantic-reuse](../open/opt.semantic.probe-local-semantic-reuse.md)
- [opt.semantic.flow-transfer-identity](../closed/opt.semantic.flow-transfer-identity.md)
- [opt.semantic.cfg-dirty-worklist](../closed/opt.semantic.cfg-dirty-worklist.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The attachment stores AST references; the generic graph solver takes `_attachment` but delegates evaluation to a callback. Four production loop paths still invoke source-level probes. The `for` path runs a final real pass. `TransferInputSnapshot` also builds whole-flow keys and clones local constraints/types. Focused closure of opt.semantic.flow-transfer-identity/008 is infrastructure evidence, not removal of production replay.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/flow/graph.rs#L65-L120`](../../../../telos-semantic/src/checker/flow/graph.rs#L65-L120)
- [`telos-semantic/src/checker/flow/worklist.rs#L92-L161`](../../../../telos-semantic/src/checker/flow/worklist.rs#L92-L161)
- [`telos-semantic/src/checker/statement.rs#L596-L613`](../../../../telos-semantic/src/checker/statement.rs#L596-L613)
- [`telos-semantic/src/checker/expression.rs#L1548`](../../../../telos-semantic/src/checker/expression.rs#L1548)
- [`telos-semantic/src/checker/expression.rs#L5969`](../../../../telos-semantic/src/checker/expression.rs#L5969)
- [`telos-semantic/src/checker/expression.rs#L6088`](../../../../telos-semantic/src/checker/expression.rs#L6088)
- [`telos-semantic/src/checker/flow/state.rs#L1050`](../../../../telos-semantic/src/checker/flow/state.rs#L1050)

## Required target

Elaborate stable source identities and flow operations once, execute dependency-local transfer obligations under the current abstract state, and publish only an authoritative converged analysis. Flow-dependent call resolution and bidirectional typing must remain re-evaluable; do not freeze a first-pass target.

## Implementation sequence

1. Inventory the four production callers, each loop/branch form, synthetic and source CFG topology, implicit effects, local binding identity allocation, static iteration sidecars, and final-pass publication requirements. Baseline source replay, transfer evaluations, flow-key entries, joins and allocations per callable.
2. Introduce a compact transfer arena over existing graph/attachment identities. Separate structural elaboration (stable source/lexical identities) from operations consuming current facts. Start with binding read/write, condition refinement and join; add effect invalidation, call obligations, pattern bindings and abrupt exits in certified slices. Retain conservative source fallback for unsupported operations, explicitly counted.
3. Define an explicit solver result distinguishing convergence, conservative widening, budget exhaustion, cancellation and internal failure. The current generic loop's `break` followed by `Ok(node_outputs)` is insufficient for a production cutover; never treat partial results as convergence. Validate outgoing-edge ownership and explicitly retract previously reachable successors absent from a new result.
4. Use shared resource control. Schedule a node only when its input changes; first use full exact snapshots, then certified read sets and delta keys. Include relevant field state, alias/effect invalidation, proof/rigid/local constraints, expected context and observed semantic authority; unknown inputs use conservative keys. Preserve widening and reachability semantics and finite iteration grant accounting.
5. Route the simplest production loop through transfers behind a reference comparison path. Extend to while/while-let/whileTrue/for after verifying actual callers. For publication initially retain one final authoritative source pass; only replace it when complete checked facts, diagnostics, effects, dependencies and sidecars can be produced from stable transfers.
6. Eliminate legacy whole-region replay on all certified production paths. Record fallback reasons and verify original scanner source (not merely the helper-split mitigation).

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No new language flow semantics, no budget increase to hide replay, no second CFG authority, no immediate elimination of necessary final publication.

## Detailed implementation contract

### Why the current optimization stops short

The closed opt.semantic.flow-transfer-identity/008 slices established transfer identity and scheduling primitives. They did not turn the checker into a flow-transfer interpreter. The distinction matters: putting an AST callback into a worklist merely changes the order of expensive source re-entry. Reconstructing scopes, binding facts, contextual argument inference and call obligations for every loop iteration repeats work even if the corresponding source operation has no changed semantic inputs.

The existing [predicate transfer implementation](../../../../telos-semantic/src/checker/flow/transfer.rs#L20-L82) already provides a bounded semantic operation, including explicit contradiction and resource terminals. Reuse `apply_predicate_with_control`, not the compatibility wrapper that creates its own control. The source attachment is a useful bridge for mapping operations to source IDs, not the final executable representation.

### Patch A — production-path inventory and contract tests

| Area | Required source inventory / evidence |
|---|---|
| Loop frontends | The four production call sites; exact condition and body elaboration, while-let pattern bindings, for iteration contracts and synthetic calls |
| Control | Loop frames, normal backedge, explicit continue/break, throw, return, nonlocal exits, unreachable paths |
| Local identities | Source expression IDs, binding IDs, scoped inference frames, rigid IDs, local constraints |
| Published products | Checked expressions, selected calls, call boundaries, proof dependencies, field initialization, static definitions and diagnostics |
| Solver | Loop convergence/widening, graph edge ownership, step limit, edge retraction, nested resource control |

Before replacing any frontend, obtain paired traces for one simple loop and one nested loop. Count probe calls, distinct source operations, repeated relation/inference work and final pass evaluations. Preserve the old implementation as a test-only oracle or temporary comparison switch with identical inputs and no shared mutable authority between reference runs.

### Patch B — define an internal semantic transfer arena

The following sketch defines responsibilities, not a required public API:

```rust
enum SemanticTransfer {
    ReadBinding { binding: BindingId, out: ValueSlot },
    WriteBinding { binding: BindingId, input: ValueSlot },
    Refine { predicate: PredicateId },
    CallObligation { site: CallSiteId, operands: OperandListId },
    Invalidate { effects: EffectSummaryId },
    Branch { condition: ValueSlot },
    Exit { kind: ExitKind },
    ConservativeSource { source: SourceOperationId },
}
struct TransferResult {
    edges: EdgeStateDelta,
    observed: TransferReadSet,
    publication: LocalPublicationDelta,
}
```

Keep an explicit mapping from transfer identity to source identity and scope. A value slot is local to one elaborated callable, not an executable register or portable runtime ID. A CallObligation stores stable site information, not necessarily a frozen call target; changing receiver facts or expected types can change its selection. Unsupported AST forms initially use a counted conservative fallback, without pretending that a whole-source callback is optimized.

### Patch C — scheduler and lattice invariants

- Each outgoing edge belongs to the current node. A transfer returns all current successor states or explicit deltas including removed edges; a previously reachable edge omitted from a new result becomes unreachable.
- Join reachable incoming states only. An edge change schedules its target; a node whose exact semantic input is unchanged can skip execution.
- A settled header is a fixed point under the existing normative join/widening rule. Step exhaustion is not convergence. Return a discriminated terminal or a separately certified widening result; do not return partial outputs as ready.
- Nested regions share the caller control and finite grants. Neither speculative replay nor transfer evaluation gets a new default budget.
- Retraction must schedule downstream joins even when the removed edge was the only reachable predecessor. Never preserve a stale refinement after a branch becomes impossible.

For initial migration keep whole-state keys to minimize semantic risk. Later project only a verified read set: binding current and contract facts, fields and initialization, reachability/poisoning, active constraints, relevant expected type and semantic dependency authority. A generation counter can skip equality work only if its update discipline is exhaustive. Hash equality alone does not prove state equality.

### Patch D — publish without repeated elaboration

First production cutover may retain one final real pass, charged and counted separately. Do not publish intermediate probe diagnostics or ephemeral inferred types. Later allow transfer results to be committed only where they contain the complete checked expression/type facts, call specialization, coercion/effect/flow sidecars, source attachments, proof dependencies and diagnostics under the final stable header. If some product requires original source checking, keep that product on the reference lane and explicitly account for it.

### Differential fixtures and failure modes

| Fixture | Required observation |
|---|---|
| Invariant loop with one changing local | Unrelated elaboration not repeated on certified lane |
| Nested loops with changed outer fact | Inner region invalidated only when its observed state changes |
| While-let with pattern/GADT evidence | Branch-local refinements do not escape |
| Continue/break through nested match | Correct destination edge and definite initialization |
| Field assignment/opaque call | Stale alias-sensitive facts killed |
| Reachable to unreachable backedge | Edge retracted, downstream state recomputed |
| Exhausted or cancelled analysis | Exact terminal, no ready partial products |
| Monolithic CLI scanner | Real original source checks; helper split is not substitute |

### Completion boundaries

Separate evidence for transfer arena, bounded evaluator, production frontend cutover, dependency-specific scheduling and final publication reuse. Close the production replay slice only when each supported frontend is demonstrably routed through the evaluator. Remaining fallback cases must be named and measured. If final publication remains, it is a recorded residual, not a hidden implementation detail.

## Verification and acceptance

- [ ] Optimized/reference canonical types, dispatch, flow facts, diagnostics, abrupt edges, static products and lowering agree; include nested loops, GADT patterns, field initialization, opaque calls, closures and unreachable-edge retraction.
- [ ] Cancellation, exact resource terminal, widening and exhausted iterations do not publish partial ready products; test finite iteration and nested resource grants.
- [ ] With fixed changed facts and growing invariant loop work, source replay and affected transfer counts are measured separately; no whole-body probe for certified lanes; final pass counted explicitly.
- [ ] Original monolithic CLI scanner and synthetic scaling matrix pass under normal agreed policy; opt.semantic.scaling-regression-and-qualification and opt.compile.final-qualification integrated release qualification remain authoritative.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
