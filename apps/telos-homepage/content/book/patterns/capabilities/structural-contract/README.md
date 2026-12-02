# Structural Contract

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Describe a consumer-owned behavioral surface.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Consumer protocol and candidate surfaces](diagrams/capabilities-structural-contract-overview.diagram.svg)

The illustrative protocol requires area. Extra entries depend on open or closed surface rules.

## Representative design

A quote consumer depends on pricing behavior, not engine ancestry.

Declare QuoteService from the required selector contract, with an open extension tail in the source example. Independent providers can satisfy the contract when their route set covers every admitted call.

## Guarantees and trade-offs

Structural compatibility is behavioral, not an automatic security membrane. Additional operations on the original receiver may still be accessible. Use a nominal trait for owned conformance/evidence or an authority-confined capability for security.

## Representative walkthrough

Read [Consumer-Defined Protocol](consumer-defined-protocol.md) for the source-oriented design and expected demonstration. Calling requestQuote with a physical offering selects the physical price route; a provider missing required coverage is rejected. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/compat_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("conformance explains and agrees with the is operator") || {
  let circle = Circle(radius: 3)
  let text = Text("hi")
  Test.expect(Conformance.agreesWithIs<HasArea>(circle), "circle satisfies area")
  Test.expect(Conformance.agreesWithIs<HasArea>(text), "text does not, and both ways agree")
  Test.expect(Conformance.agreesWithIs<HasTitle>(text), "text has no title either")
  let report = Conformance.explain<HasArea>(text)
  Test.expect(not report.isCompatible, "explain reports the gap")
  Test.expectContains(report.render, "missing area", "and names it")
}
```

Expected assertions (not observed): Consumer-defined HasArea: Circle agrees with membership; Text lacks area.

See [Consumer-Defined Protocol](consumer-defined-protocol.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Consumer-Defined Protocol | QuoteService accepts independent provider | [consumer-defined-protocol.md](consumer-defined-protocol.md) |
| Open Surface | Additional selectors admitted by open tail | [open-surface.md](open-surface.md) |
| Closed Surface | Exact extension shape, root base remains | [closed-surface.md](closed-surface.md) |
| Optional Operation | Optional route is not guaranteed to exist | [optional-operation.md](optional-operation.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/dispatch_pricing.telos](../../../../../../../examples/ecom/src/dispatch_pricing.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/surfaces.md](../../../../../../../docs/spec/lang/dispatch/surfaces.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [capabilities/foundations.md](../foundations.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: CAP12, CAP13, P01.
