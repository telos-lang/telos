# Behavioral Test Double

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Test behavioral contracts without discarding type relationships.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Doubles have different obligations](diagrams/verification-behavioral-test-double-overview.diagram.svg)

Spies, stubs and snapshots support different kinds of observation.

## Representative design

Observe an operation without replacing its admitted behavior.

Weave Spy owns a CallLog and implements typed interception. The log records Observed calls; compare the selected operation, arguments admitted for recording and returned result.

## Guarantees and trade-offs

Observation may alter timing and expose sensitive inputs; the actual log retention and failure path need review. Use a stub when a deterministic replacement is necessary, not merely observation.

## Representative walkthrough

Read [Spy](spy.md) for the source-oriented design and expected demonstration. An invocation through the spy agrees with direct execution and contributes the expected record count. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/tape_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("a spy records arguments, results and failures") || {
  let log = CallLog()
  let svc = Weave.of(Accounts()).with(Spy(log)).build
  svc.open("a", balance: 5)
  svc.deposit("a", amount: 5)
  Test.expectRaises("overdraft", || { svc.withdraw("a", amount: 99) })
  let deposit = Selector.parse("deposit(_,amount)").unwrap
  let withdraw = Selector.parse("withdraw(_,amount)").unwrap
  Test.expectEqual(log.count, 3, "three calls")
  Test.expectEqual(log.timesCalled(deposit), 1, "deposit once")
  Test.expect(log.wasCalled(deposit, with: Pack("a", amount: 5)), "arguments are structural packs")
  Test.expect(not log.wasCalled(deposit, with: Pack("a", amount: 6)), "different arguments differ")
  let failed = log.of(withdraw).at(0)
  Test.expect(failed.failure.isSome and failed.result.isNone, "the failure is recorded, not a result")
}
```

Expected assertions (not observed): CallLog observes three calls and exact deposit arguments; failed withdrawal has failure but no result.

See [Spy](spy.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Typed Stub | Return admitted exact result; reject incompatible stub | [typed-stub.md](typed-stub.md) |
| Spy | Record invocation while retaining result semantics | [spy.md](spy.md) |
| Structural Snapshot Test | Capture authorized data shape and compare | [structural-snapshot-test.md](structural-snapshot-test.md) |

## Source and verification notes

- Source seed: [packages/weave/src/testing](../../../../../../../packages/weave/src/testing). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/typed-callables.md](../../../../../../../docs/spec/lang/dispatch/typed-callables.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.
