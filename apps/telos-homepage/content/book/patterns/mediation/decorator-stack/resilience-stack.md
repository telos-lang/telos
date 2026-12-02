# Resilience Stack

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Compose retry and other resilience controls with a deliberate nesting order.

## Design

Weaver builds a surface through layers. Write the activation order explicitly: an outer deadline covers the complete inner retry sequence only if deadline/cancellation semantics support it. An inner per-attempt timeout differs from an overall timeout.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/aspects_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("proxy circuit ignores inner weave policy rejections") || {
  let clock = ManualClock(0)
  let counter = Counter(clock: ManualClock(0), cost: Duration.milliseconds(1))
  let budget = Budget(1)
  let breaker = CircuitBreaker(
    scope: BreakerScope::Whole,
    threshold: 1,
    cooldown: Duration.seconds(60),
    clock: clock
  )

  // Layers are added inside-out: Metered is inner, CircuitBreaker is outer.
  let svc = Weave.of(counter)
    .with(Metered(budget))
    .with(breaker)
    .build

  Test.expectEqual(svc.double(2), 4, "first call reaches the target")
  let firstQuota = Test.expectRaises("inner quota rejects", || { svc.double(2) })
  Test.expectContains(firstQuota, "call budget", "quota rejection propagates")

  let secondQuota = Test.expectRaises("outer circuit remains closed", || { svc.double(2) })
  Test.expectContains(secondQuota, "call budget", "policy rejection did not become CircuitOpenError")
  Test.expectEqual(counter.runs, 1, "neither rejected call reached the target")
  Test.expectEqual(
    breaker.circuitFor(Selector.parse("double(_)").unwrap).failures,
    0,
    "inner weave policy errors do not count as downstream failures"
  )
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Metered inside CircuitBreaker: first call succeeds; quota rejections leave target runs at one and breaker failures zero.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A first retryable error and second success follow the chosen attempt policy; observe effect counts and elapsed budget at each layer.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

The existing Weaver API is a source anchor, not evidence of a production timeout or cancellation implementation. Changing stack order changes observable behavior.

## Alternatives and trade-offs

Use a single wrapper when policies share state and ordering cannot safely be factored.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/proxies.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/weaver.telos) — locate `class Weaver`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
