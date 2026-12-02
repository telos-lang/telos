# Behavioral Parity

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Compare semantically equivalent execution mechanisms.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Same contract, multiple execution routes](diagrams/verification-behavioral-parity-overview.diagram.svg)

Compare the same input and observation across independent routes; sample agreement is not a universal proof.

## Representative design

Demonstrate that acquisition and activation preserve the semantics of ordinary dispatch.

Use equivalent receiver state, selector and argument pack across direct, bound and unbound/rebound paths. The ecom pricing parity test exercises the intersection route and distinct runtime variants.

## Guarantees and trade-offs

Equal outputs on one fixture do not establish parity for effects, failures, live receiver changes or every route. Expand the matrix to exact Method and frozen families only when their different semantics are part of the test.

## Representative walkthrough

Read [Direct–Family Parity](direct-family-parity.md) for the source-oriented design and expected demonstration. Physical online resolves to physical-online; digital online resolves to online, and digital store resolves to general. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/tape_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("a recording replays identically on a fresh instance") || {
  let tape = Tape()
  let svc = Weave.of(Accounts()).with(Recording(tape)).build
  svc.open("a", balance: 200)
  svc.deposit("a", amount: 50)
  svc.balance("a")
  svc.describe("a", verbose: false)
  Test.expectRaises("recorded failure", || { svc.withdraw("a", amount: 9999) })
  Test.expectEqual(tape.size, 5, "five takes")
  let divergences = Replay.against(tape, Accounts())
  Test.expectEqual(divergences.size, 0, "same implementation, same history")
}
```

Expected assertions (not observed): Five takes including failure, zero divergences on fresh Accounts.

See [Record–Replay Differential](record-replay-differential.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Direct–Family Parity | Direct, bound, unbound/rebound calls agree | [direct-family-parity.md](direct-family-parity.md) |
| Static–Runtime Parity | Same eligible tariff expression | [static-runtime-parity.md](static-runtime-parity.md) |
| Record–Replay Differential | Replay typed observation and compare outcome | [record-replay-differential.md](record-replay-differential.md) |
| Behavioral Migration Harness | Old/new surface compatibility and differential behavior | [behavioral-migration-harness.md](behavioral-migration-harness.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/dispatch_pricing.telos](../../../../../../../examples/ecom/src/dispatch_pricing.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/typed-dispatch.md](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: V03.
