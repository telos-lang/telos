# Typed Router

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Select executable contracts within a certified behavioral envelope.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Registry admission and selection](diagrams/dispatch-typed-router-overview.diagram.svg)

Registration, selection and checked delivery are separate steps. Missing or ambiguous routes are not successful dispatches.

### Registration and checked command delivery

![Registration and checked command delivery](diagrams/typed-command-delivery.diagram.svg)

Illustrative registry use: registration establishes an admitted handler contract, then delivery checks the runtime command before calling the selected handler.

## Representative design

Route a request through runtime selection while retaining its admitted return contract.

Weave Send exposes typed and checked reflective activation paths. Establish the required selector and argument pack, resolve the candidate, then check any dynamic boundary before delivering.

## Guarantees and trade-offs

A selector string alone is not executable evidence. Do not claim arbitrary Any results are safely castable. Use an indexed command interpreter for closed command sets and known response indices.

## Representative walkthrough

Read [Reflective Command Bus](reflective-command-bus.md) for the source-oriented design and expected demonstration. A compatible command returns its declared result; a missing or incompatible route terminates at the boundary. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/dispatch_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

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

Expected assertions (not observed): Discover attributed handlers; Deposit returns 1, BigDeposit 2, Withdrawal 3; three cached choices.

See [Plugin Registry](plugin-registry.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Selector-Indexed Policy | Select policy by exact selector and admitted route | [selector-indexed-policy.md](selector-indexed-policy.md) |
| Reflective Command Bus | Checked activation preserving result contract | [reflective-command-bus.md](reflective-command-bus.md) |
| Plugin Registry | Typed executable plugin entry with checked registration | [plugin-registry.md](plugin-registry.md) |
| Dynamic Configuration | Replace behavior within a static surface envelope | [dynamic-configuration.md](dynamic-configuration.md) |

## Source and verification notes

- Source seed: [packages/weave/src/dispatch](../../../../../../../packages/weave/src/dispatch). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/typed-dispatch.md](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.
