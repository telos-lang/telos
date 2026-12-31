---
ticket_code: T0240
status: closed
priority: P0
work_unit: T1
gate: G1
decisions: [D1, D2, D3, D4, D5, D6, D7, D8, D9, D10, D11]
depends_on: []
---

# Map the ratified design to the effective language and runtime contracts

Closed · P0 · [T1](../../plans/universe/errors/implementation.md#t1-baseline-and-specification-changes) · [G1](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D3, D4, D5, D6, D7, D8, D9, D10, D11](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Ready to start. This ticket has no prerequisites.

## Scope

Give implementers an authoritative rule for every change to the existing Error class, Result selectors, attributes, exception flow and host contract.

## Implementation

1. Reconcile the historical DIAG001 result program and rich diagnostics checkpoint. Identify the owning records and the accepted specification for each rule under `docs/spec`. Keep retained proposals separate.
2. For each of D1–D11 write the current rule, approved target, required amendment, affected clients, negative control and publication owner. Identify which changes can remain private until the coordinated cutover.
3. Resolve the existing class-only catch restriction, exact case spelling, primitive floor, final member mediation, discarded failures and legacy `Err` alias. Separate the G8 syntax decision from its enablement.

## Acceptance criteria

- [x] Every decision maps to an owner, executable discriminator and gate. The plan records unresolved authority conflicts with a named disposition before an affected public change.
- [x] The compatibility table distinguishes `Result::Error` from the trait, a proxy from its target, a guest raise from termination and a returned failure from an abrupt exit.
- [x] The execution handoff identifies the rollback pair, the temporary compatibility boundary and who can approve removal. It gives no implementation credit for reference tests alone.

## Verification

Review the matrix against the specification indexes and the existing checkpoint records linked from T1. Cross-check the baseline ledger when the two G1 tickets join. Record a decision amendment for any semantic conflict.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/attributes.telos`](../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`result.telos`](../../plans/universe/errors/source/universe/src/result.telos) · [`callable/closure.telos`](../../plans/universe/errors/source/universe/src/callable/closure.telos)
- Rust reference · [`flow.rs · Operation`](../../plans/universe/errors/source/rust/src/flow.rs#L24) · [`control.rs · Exit`](../../plans/universe/errors/source/rust/src/control.rs#L200) · [`recipe.rs · Plan`](../../plans/universe/errors/source/rust/src/recipe.rs#L104)
- Integration points · [`docs/spec/README.md`](../../../spec/README.md) · [`docs/spec/lang/diagnostic/error-model.md`](../../../spec/lang/diagnostic/error-model.md) · [`docs/spec/lang/diagnostic/runtime-exceptions.md`](../../../spec/lang/diagnostic/runtime-exceptions.md) · [`docs/spec/lang/diagnostic/result.md`](../../../spec/lang/diagnostic/result.md) · [`docs/spec/lang/objects/final-members.md`](../../../spec/lang/objects/final-members.md) · [`docs/spec/lang/dispatch/proxies.md`](../../../spec/lang/dispatch/proxies.md)
- Design and evidence · [authority and conflicts](../../plans/universe/errors/current-state.md#authority-and-conflicts) · [ratification register](../../plans/universe/errors/decisions.md#ratification-register) · [retiring the class root](../../plans/universe/errors/migration.md#retiring-the-class-root)

## Execution evidence

See the [G1 receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md), [decision map](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-contracts.md) and [rollback boundary](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-handoff.md).
