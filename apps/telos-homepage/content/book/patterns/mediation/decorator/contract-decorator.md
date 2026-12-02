# Contract Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Check documented preconditions and postconditions at a behavioral boundary.

## Design

Contracts uses Phase and Clause to represent checks; the interceptor verifies the relevant selector and subject before or after proceeding.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("contracts check preconditions and postconditions against caller types") || {
  let counter = Counter(clock: ManualClock(0), cost: Duration.milliseconds(1))
  let contracts = Contracts()
    .requires<Pack<Int>>(SelectorPattern.from(#double(_)), "n >= 0", |arguments| { Args.first(arguments) >= 0 })
    .ensures<Int>(SelectorPattern.from(#double(_)), "even", |result| { result % 2 == 0 })
    .requires<Pack<String>>(SelectorPattern.from(#double(_)), "never applies", |arguments| { false })
  let svc = Weave.of(counter).with(contracts).build
  Test.expectEqual(svc.double(2), 4, "valid call")
  let message = Test.expectRaises("negative argument", || { svc.double(-1) })
  Test.expectContains(message, "precondition failed: n >= 0", "precondition message")
  Test.expectEqual(counter.runs, 1, "a failed precondition does not deliver")
  Test.expectEqual(contracts.violations, 1, "one violation")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): double(2) returns 4; negative argument fails before delivery; one violation.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A failed precondition prevents the underlying call; a failed postcondition is reported according to the violation contract.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A postcondition cannot undo a completed side effect. Runtime clause checks do not replace static type evidence.

## Alternatives and trade-offs

Use a validated constructor to establish durable value invariants rather than repeatedly checking them at each operation.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/contracts.telos) — locate `class Contracts`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
