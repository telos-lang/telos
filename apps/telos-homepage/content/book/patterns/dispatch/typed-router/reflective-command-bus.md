# Reflective Command Bus

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Route a request through runtime selection while retaining its admitted return contract.

## Design

Weave Send exposes typed and checked reflective activation paths. Establish the required selector and argument pack, resolve the candidate, then check any dynamic boundary before delivering.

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
suite.case("a registry reports missing and ambiguous handlers") || {
  let registry = Registry.standard
  Test.expectRaises("nothing registered", || { registry.dispatch<Deposit, Int>(Deposit()) })
  Test.expectEqual(registry.tryDispatch<Deposit, Int>(Deposit()), Option<Int>::None, "tryDispatch reports None")
  registry.bind(Handlers(), Selector.parse("onDeposit(_)").unwrap)
  Test.expectEqual(registry.dispatch<Deposit, Int>(Deposit()), 1, "after bind")
  let _ = Test.expectRaises("a method with the wrong shape cannot be bound", || {
    registry.bind(Accounts(), Selector.parse("deposit(_,amount)").unwrap)
  })
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Missing dispatch raises; tryDispatch is None; binding onDeposit returns 1; incompatible shape raises.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A compatible command returns its declared result; a missing or incompatible route terminates at the boundary.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A selector string alone is not executable evidence. Do not claim arbitrary Any results are safely castable.

## Alternatives and trade-offs

Use an indexed command interpreter for closed command sets and known response indices.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Full repository source](../../../../../../../packages/weave/src/dispatch/reflective.telos) — locate `class Send`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
