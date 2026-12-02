# Dynamic Composite

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Delegate an admitted operation to a selected compatible provider from a collection.

## Design

Composite in Weave owns an ordered delegate list and observes forwarded/missed operations. Decide how a compatible candidate is located before invoking it; distinguish no candidate from a provider failure.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/dispatch_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a composite forwards unknown messages to the first delegate that understands them") || {
  let composite: Dynamic = Composite(Lists.pair(Greeter(), Shouter()))
  Test.expectEqual(composite.greet("ada"), "hello ada", "first delegate wins")
  Test.expectEqual(composite.twice(4), 8, "second delegate serves what the first lacks")
  let _ = Test.expectRaises("nobody understands", || { composite.missing(1) })
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Composite selects the first admitting delegate; greet returns hello ada, twice(4) returns 8, missing raises.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A compatible delegate supplies the operation; an unsupported selector has a well-defined miss rather than arbitrary fallback.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A collection of Any delegates does not establish compile-time coverage by itself. Dynamic selection must check the contract.

## Alternatives and trade-offs

Use a fixed nominal aggregate when providers and ownership are known statically.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../packages/weave/src/dispatch/delegation.telos) — locate `class Composite`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
