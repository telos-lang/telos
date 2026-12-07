# opt.semantic.cfg-transfer — Replace production loop source replay with semantic transfers

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **1 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L–XL**  
Expected benefit: **Very high on flow-heavy code; unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001 baseline; coordinate SBUD-004/005; independent of persistent values.

## Existing ownership

- [SBUD-004-cfg-worklist-loop-fixed-point-analysis](../../open/semantic-analysis-budget-optimization/SBUD-004-cfg-worklist-loop-fixed-point-analysis.md)
- [SBUD-005-probe-local-semantic-reuse](../../open/semantic-analysis-budget-optimization/SBUD-005-probe-local-semantic-reuse.md)
- [SCN-007-flow-transfer-identity](../../closed/semantic-compilation-next-wave/SCN-007-flow-transfer-identity.md)
- [SCN-008-cfg-dirty-worklist](../../closed/semantic-compilation-next-wave/SCN-008-cfg-dirty-worklist.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The attachment stores AST references; the generic graph solver takes `_attachment` but delegates evaluation to a callback. Four production loop paths still invoke source-level probes. The `for` path runs a final real pass. `TransferInputSnapshot` also builds whole-flow keys and clones local constraints/types. Focused closure of SCN-007/008 is infrastructure evidence, not removal of production replay.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/flow/graph.rs#L65-L120`](../../../../../telos-semantic/src/checker/flow/graph.rs#L65-L120)
- [`telos-semantic/src/checker/flow/worklist.rs#L92-L161`](../../../../../telos-semantic/src/checker/flow/worklist.rs#L92-L161)
- [`telos-semantic/src/checker/statement.rs#L596-L613`](../../../../../telos-semantic/src/checker/statement.rs#L596-L613)
- [`telos-semantic/src/checker/expression.rs#L1548`](../../../../../telos-semantic/src/checker/expression.rs#L1548)
- [`telos-semantic/src/checker/expression.rs#L5969`](../../../../../telos-semantic/src/checker/expression.rs#L5969)
- [`telos-semantic/src/checker/expression.rs#L6088`](../../../../../telos-semantic/src/checker/expression.rs#L6088)
- [`telos-semantic/src/checker/flow/state.rs#L1050`](../../../../../telos-semantic/src/checker/flow/state.rs#L1050)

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

## Verification and acceptance

- [ ] Optimized/reference canonical types, dispatch, flow facts, diagnostics, abrupt edges, static products and lowering agree; include nested loops, GADT patterns, field initialization, opaque calls, closures and unreachable-edge retraction.
- [ ] Cancellation, exact resource terminal, widening and exhausted iterations do not publish partial ready products; test finite iteration and nested resource grants.
- [ ] With fixed changed facts and growing invariant loop work, source replay and affected transfer counts are measured separately; no whole-body probe for certified lanes; final pass counted explicitly.
- [ ] Original monolithic CLI scanner and synthetic scaling matrix pass under normal agreed policy; SBUD-010 and SCN-023 integrated release qualification remain authoritative.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
