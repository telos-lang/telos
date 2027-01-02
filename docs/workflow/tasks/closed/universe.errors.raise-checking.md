---
ticket_code: T0243
status: closed
priority: P0
work_unit: T2
gate: G2
decisions: [D1, D6, D7]
depends_on: [T0242]
---

# Resolve throw and the final raise member through one semantic operation

Closed · P0 · [T2](../../plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime) · [G2](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Prove conformance and class composition](universe.errors.conformance.md).

## Scope

Publish one checked operation for `throw e` and a send bound to the canonical final slot. Preserve ordinary dispatch for unrelated methods.

## Implementation

1. Resolve the operand once. Retain normalized type, Error witness or checked Dynamic boundary, exposed selector, mediation plan, written range and bottom result in the semantic product.
2. Use ordinary dispatch and conformance facts for direct, generic, existential and transformed receivers. Feed flow, source indexing and portable lowering from that product.
3. Keep a reached static raise in the static evaluator's existing diagnostic channel. Exclude advisory flow conclusions from formal proof and avoid runtime effects during analysis.

## Acceptance criteria

- [x] Known non-errors, broad Any without narrowing and unconstrained generics fail even when their value is a variable. Dynamic records one membership check.
- [x] Hiding the route or projecting a returning route rejects `throw`. A returning same-spelled send retains its ordinary result. A forwarding proxy preserves mediation.
- [x] Checked throw and final-slot send both terminate their branch, retain distinct source spans and survive export and import. Removing a witness changes dependent diagnostics and restoring it agrees with cold analysis.

## Verification

Use positive and negative semantic fixtures under the shared semantic harness. Compare the operation and reachability facts before and after an import rename, an edited bound and a same-named ordinary method. Inspect exported facts for inference-local IDs.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/type_error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`flow.rs · resolve`](../../plans/universe/errors/source/rust/src/flow.rs#L42) · [`flow.rs · raise_uses_exact_member_and_keeps_mediation`](../../plans/universe/errors/source/rust/tests/flow.rs#L16)
- Integration points · [`telos-semantic/src/checker/statement.rs`](../../../../telos-semantic/src/checker/statement.rs) · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs) · [`telos-semantic/src/checker/flow/graph.rs`](../../../../telos-semantic/src/checker/flow/graph.rs) · [`telos-semantic/src/artifact/operational.rs`](../../../../telos-semantic/src/artifact/operational.rs) · [`telos-semantic/src/source_index/occurrence.rs`](../../../../telos-semantic/src/source_index/occurrence.rs)
- Design and evidence · [one operation behind throw and raise](../../plans/universe/errors/handling.md#one-operation-behind-throw-and-raise) · [behavioral oracles that are easy to miss](../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)

## Acceptance review

The checker selects the registered final requirement, opens Dynamic at
the operand and rejects lookalikes, Any and unbounded parameters.
The direct send and throw retain the same witness, distinct ranges,
Never and no normal return after import. The alias and generic bound
edit test compares flow and diagnostics against cold analysis.
A surface hiding the member has no authority. A transformed send retains
Pair<Never> as its ordinary result and cannot justify a throw.
The forwarding proxy carries only its checked final route. The VM
intercepts both spellings and rejects a Dynamic throw of the proxy itself.

See the [implementation and focused verification](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#approved-continuation).
