# Failover Chain

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Attempt an equivalent operation on an alternative provider after an admitted failure.

## Design

Separate candidate order and eligible failure from successful result. Weave Failover maintains delegates and a failover counter; inspect its actual failure policy before adopting it.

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

Expected assertions (not observed): The second half checks Failover; fetch(1) returns 2 after primary failure.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: The first provider fails in an admitted way; the second succeeds. A successful first provider prevents later attempts.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Retrying a send can repeat side effects; a broad exception policy may hide terminal domain errors.

## Alternatives and trade-offs

Use a retry decorator for repeated attempts on one target; use failover when a different provider is necessary.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../packages/weave/src/dispatch/delegation.telos) — locate `class Failover`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
