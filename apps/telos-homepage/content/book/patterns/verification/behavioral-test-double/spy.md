# Spy

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Observe an operation without replacing its admitted behavior.

## Design

Weave Spy owns a CallLog and implements typed interception. The log records Observed calls; compare the selected operation, arguments admitted for recording and returned result.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/tape_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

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

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): CallLog observes three calls and exact deposit arguments; failed withdrawal has failure but no result.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: An invocation through the spy agrees with direct execution and contributes the expected record count.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Observation may alter timing and expose sensitive inputs; the actual log retention and failure path need review.

## Alternatives and trade-offs

Use a stub when a deterministic replacement is necessary, not merely observation.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Full repository source](../../../../../../../packages/weave/src/testing/doubles.telos) — locate `data Spy`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
