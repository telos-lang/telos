# Hierarchical Event Bus

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Deliver typed payloads through nested event handlers without converting every event into Any.

## Design

Use EventTopic<T> to recover exact payloads from a DomainEvent, then route to a handler accepting T. A parent bus may delegate a subtree, but must preserve topic identity and define delivery order.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/dispatch_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("publish runs every admitting handler, most specific first") || {
  let handlers = Handlers()
  let registry = Registry.standard.discover(handlers)
  Test.expectEqual(registry.publish<BigDeposit>(BigDeposit()), 3, "three handlers admit a BigDeposit")
  Test.expectEqual(handlers.log.join(","), "big,deposit,any", "specific before general")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Registry.publish delivers BigDeposit to three handlers in order big,deposit,any.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

Order events reach order handlers; refund handlers do not receive order payloads. Nested routing preserves the same payload contract.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Hierarchical delivery needs an explicit loop, duplicate-delivery and failure policy. Topic typing alone does not guarantee reliable messaging.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Repository reference](../../../../../../../examples/ecom/src/events.telos); locate `export fn deliver` (line 57).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
