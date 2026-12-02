# Typed Interceptor Decorator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Intercept an operation generically without replacing its selected result type with Any.

## Design

Implement Intercept<S> over Site and Arm constrained by CallSite<S> and Intercepted<S>. Invocation exposes the admitted operation and proceed; return Arm::Result. Retry is one concrete source example of this generic contract.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/interception_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("proceed is repeatable and each call is a fresh send") || {
  let clock = ManualClock(0)
  let counter = Counter(clock: clock, cost: Duration.milliseconds(1))
  let svc = Weave.of(counter).with(Twice()).build
  Test.expectEqual(svc.double(21), 42, "answer of the second delivery")
  Test.expectEqual(counter.runs, 2, "target ran twice for one call (INT-PROCEED-REPEATABLE)")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Twice implements Intercept<S> and returns Arm::Result. double(21) returns 42, target runs twice.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: The interceptor can observe or repeat an admitted send and must return the selected arm's result or fail through an admitted boundary.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A well-typed interceptor is not necessarily transparent: it may change effect count, timing or failures. Repeated proceed reselects the target.

## Alternatives and trade-offs

Prefer a semantic wrapper for a small domain API; use generic interception when selector-independent behavior is necessary.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/retry.telos) — locate `impl<S> Intercept<S> for Retry`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
