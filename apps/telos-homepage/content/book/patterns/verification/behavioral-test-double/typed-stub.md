# Typed Stub

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Replace an operation in a test without allowing an incompatible result to masquerade as the selected arm's result.

## Design

The current Stubs API stores Any answers and Stubbing intercepts activation. Require the selected result contract to be checked before returning; verify the checked boundary rather than claiming the registration API is statically typed.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/tape_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("stubs answer without delivering, after a reified type check") || {
  let counter = Counter(clock: ManualClock(0), cost: Duration.milliseconds(1))
  let stubs = Stubs()
    .returning(Selector.parse("add(_,_)").unwrap, 100)
    .answering(Selector.parse("double(_)").unwrap, |arguments| {
      if arguments is Pack<Int> { Args.first(arguments) * 10 } else { 0 }
    })
  let svc = Weave.of(counter).with(Stubbing(stubs)).build
  Test.expectEqual(svc.add(1, 2), 100, "canned answer")
  Test.expectEqual(svc.double(4), 40, "computed from the arguments")
  Test.expectEqual(counter.runs, 0, "neither call was delivered")
  Test.expectEqual(stubs.served, 2, "two answers served")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Stubbing checks result at invocation; add returns 100, double 40, target runs zero; adjacent wrong-type test rejects String.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A compatible value is delivered; an incompatible answer is rejected at the relevant boundary.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A test double must not accept impossible production responses. A dynamic answer registry is not proof of compile-time result compatibility.

## Alternatives and trade-offs

Use a domain-specific fake with ordinary typed methods when compile-time checking of stubs is required.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Full repository source](../../../../../../../packages/weave/src/testing/doubles.telos) — locate `data Stubbing`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
