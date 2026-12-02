# Broadcast Observer

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Deliver an event to multiple observers with an explicit delivery policy.

## Design

Broadcast owns the delegates and dispatches the selected operation to each applicable observer. For a domain event, prefer a Unit notification contract; define ordering and failure aggregation.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/dispatch_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("broadcast reaches every delegate and failover skips failing ones") || {
  let broadcast: Dynamic = Broadcast(Lists.pair(Greeter(), Shouter()))
  Test.expectEqual(broadcast.greet("ada"), "HELLO ada", "the last answer is returned")
  let flaky = Flaky(failures: 1)
  let failover: Dynamic = Failover(Lists.pair(flaky, Flaky(failures: 0)))
  Test.expectEqual(failover.fetch(1), 2, "the second delegate answered after the first failed")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): The first half checks Broadcast; greet returns HELLO ada. It checks last-result policy, not independent delivery counts.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Two matching observers both observe one notification; no observer receives an incompatible event.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Broadcast does not guarantee atomic effects, exactly-once delivery or safe parallel execution.

## Alternatives and trade-offs

Use a composite for single-provider selection, or a durable event bus when delivery must survive failures.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../packages/weave/src/dispatch/delegation.telos) — locate `class Broadcast`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
