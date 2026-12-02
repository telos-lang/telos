# Behavioral Composite

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Compose multiple behavioral providers under a single orchestration policy.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Delegate delivery policies](diagrams/behavioral-behavioral-composite-overview.diagram.svg)

Delivery and return selection differ by policy; the Broadcast last-answer behavior is specific to the current Weave example.

## Representative design

Delegate an admitted operation to a selected compatible provider from a collection.

Composite in Weave owns an ordered delegate list and observes forwarded/missed operations. Decide how a compatible candidate is located before invoking it; distinguish no candidate from a provider failure.

## Guarantees and trade-offs

A collection of Any delegates does not establish compile-time coverage by itself. Dynamic selection must check the contract. Use a fixed nominal aggregate when providers and ownership are known statically.

## Representative walkthrough

Read [Dynamic Composite](dynamic-composite.md) for the source-oriented design and expected demonstration. A compatible delegate supplies the operation; an unsupported selector has a well-defined miss rather than arbitrary fallback. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/dispatch_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("a composite forwards unknown messages to the first delegate that understands them") || {
  let composite: Dynamic = Composite(Lists.pair(Greeter(), Shouter()))
  Test.expectEqual(composite.greet("ada"), "hello ada", "first delegate wins")
  Test.expectEqual(composite.twice(4), 8, "second delegate serves what the first lacks")
  let _ = Test.expectRaises("nobody understands", || { composite.missing(1) })
}
```

Expected assertions (not observed): Composite selects the first admitting delegate; greet returns hello ada, twice(4) returns 8, missing raises.

See [Dynamic Composite](dynamic-composite.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Dynamic Composite | Forward selected operation across compatible providers | [dynamic-composite.md](dynamic-composite.md) |
| Broadcast Observer | Fan-out to observers; specify failure handling | [broadcast-observer.md](broadcast-observer.md) |
| Failover Chain | Try alternative provider under explicit failure policy | [failover-chain.md](failover-chain.md) |
| Hierarchical Event Bus | Route typed events through nested handlers | [hierarchical-event-bus.md](hierarchical-event-bus.md) |

## Source and verification notes

- Source seed: [packages/weave/src/dispatch](../../../../../../../packages/weave/src/dispatch). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/typed-dispatch.md](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.
