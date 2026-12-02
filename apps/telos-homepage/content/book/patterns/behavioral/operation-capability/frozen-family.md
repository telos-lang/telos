# Frozen Family

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Retain an operation set for predictable later activation even if live acquisition would observe changes.

## Design

Freeze the admitted arm set according to the family protocol and authority rules; preserve the receiver relationship without treating the receiver's mutable fields as a copied snapshot.

### Exact Method selection and checked invocation

![Exact Method selection and checked invocation](diagrams/exact-method-call.diagram.svg)

Illustrative selection from a frozen family, followed by checked message construction and invocation. An exact Method is distinct from a live family dispatch.

### Family and Method acquisition contracts

![Family and Method acquisition contracts](diagrams/callable-acquisition-anatomy.diagram.svg)

The four acquisition forms illustrate receiver binding and live versus frozen selection. Exact Method invocation takes a checked message and an explicit receiver. The cards annotate source usages rather than claiming these are literal Universe declarations.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/historical_pricing.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

```telos
@test
fn historicalPriceDoesNotReadNewPolicyConfiguration() -> Unit {
  let old = DiscountPolicy(1000, Money(0))
  let replacement = DiscountPolicy(2000, Money(0))
  let historical = capturePrice(Money(1000), policy: old)
  expectEqual(historical.replay.minorUnits, 900)
  expectEqual(replacement.apply(Money(1000)).minorUnits, 800)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Historical replay returns 900; replacement returns 800. This checks configuration retention, not world publication.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

Changes to the live route set do not silently alter the frozen arm set. Mutable state read by retained behavior may still change.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Frozen behavior and frozen data are independent. If repeatability needs a data snapshot, capture that explicitly.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Repository reference](../../../../../../../docs/spec/lang/dispatch/typed-callables.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
