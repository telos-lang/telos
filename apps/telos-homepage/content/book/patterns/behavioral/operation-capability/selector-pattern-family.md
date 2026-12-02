# Selector-Pattern Family

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Acquire multiple distinct selectors sharing a name without flattening their argument shapes.

## Design

The pattern &engine.price(...) acquires the matching family in the pricing source. Distinct selectors for price with and without quantity remain separate; the pattern is not a single variadic function.

### Bound family acquisition and invocation

![Bound family acquisition and invocation](diagrams/family-acquisition-call.diagram.svg)

Conceptual live-family acquisition and later invocation. The selected route can depend on admitted arguments at invocation, rather than being frozen at acquisition.

### Live family and receiver binding contracts

![Live family and receiver binding contracts](diagrams/universe-family-contract.diagram.svg)

The actual Universe family declarations distinguish live bound acquisition, unbound acquisition and the structural selector-domain specification. This is selected source anatomy, not a claim of complete runtime support.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/dispatch_pricing.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

```telos
@test
fn patternFamilyPreservesDistinctSelectors() -> Unit {
  let engine = PricingEngine(1000)
  let offering = Offering::Physical(EntityId<ProductKey>(11), "Terminal", Money(1000), 800)
  let context = PricingContext(Online, Wholesale)
  let prices = &engine.price(...)
  expectEqual(prices(offering, context: context).rule, "physical")
  expectEqual(prices(offering, context: context, quantity: 4).net.minorUnits, 3600)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): price(...) preserves both selectors; shorter call returns physical; quantity:4 gives net 3600.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: The non-quantity call selects physical pricing; the quantity call for four wholesale items yields 3600 in the source fixture.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A selector pattern defines acquisition coverage. It does not permit arbitrary labels, missing required arguments or arbitrary result widening.

## Alternatives and trade-offs

Use an exact selector reference when only one selector is needed.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Full repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) — locate `fn patternFamilyPreservesDistinctSelectors`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
