# Plugin Registry

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Register executable plugins that can be selected by a runtime type descriptor.

## Design

Weave Registry stores Binding entries and a viewer. Registration and selection should retain or validate the target/selector contract; find uses descriptor-directed selection.

### Registration and checked command delivery

![Registration and checked command delivery](diagrams/typed-command-delivery.diagram.svg)

Illustrative registry use: registration establishes an admitted handler contract, then delivery checks the runtime command before calling the selected handler.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/dispatch_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a registry dispatches by the exact type of the command") || {
  let handlers = Handlers()
  let registry = Registry.standard.discover(handlers)
  Test.expectEqual(registry.size, 3, "three handlers found through attributes")
  Test.expectEqual(registry.dispatch<Deposit, Int>(Deposit()), 1, "Deposit")
  Test.expectEqual(registry.dispatch<BigDeposit, Int>(BigDeposit()), 2, "BigDeposit: most specific handler")
  Test.expectEqual(registry.dispatch<Withdrawal, Int>(Withdrawal()), 3, "Withdrawal: only the general handler admits it")
  Test.expectEqual(registry.choices.size, 3, "three cached choices")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Discover attributed handlers; Deposit returns 1, BigDeposit 2, Withdrawal 3; three cached choices.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A compatible registered plugin executes its admitted operation; missing or ambiguous binding produces a defined failure.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

The existing registry has dynamic paths; do not describe it as fully compile-time typed. Check result and authority at the boundary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Repository reference](../../../../../../../packages/weave/src/dispatch/registry.telos); locate `class Registry` (line 54).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
