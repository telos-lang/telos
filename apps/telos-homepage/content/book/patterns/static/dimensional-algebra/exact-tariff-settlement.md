# Exact Tariff Settlement

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Keep charges exact while combining several quantities, then round only at the settlement boundary.

## Design

Represent intermediate ExactCharge<C> values with Rational minor units. Combine exact charges of the same currency before applying an explicit rounding policy to produce FiscalAmount<C>.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/commercial_units.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

```telos
@test
fn exactChargesRoundOnceAfterAggregation() -> Unit {
  let halfCent = kg.exact(Rational.of(1, over: 2)) * 1centsPerKg
  let total = halfCent + halfCent
  expectEqual(halfCent.minorUnits.numerator, 1)
  expectEqual(halfCent.minorUnits.denominator, 2)
  expectEqual(halfCent.settled(rounding: HalfEven).minorUnits, 0)
  expectEqual(total.settled(rounding: HalfEven).minorUnits, 1)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Half-cent rounds to zero; two aggregated halves round to one.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

Two fractional charges aggregate exactly and settle according to the selected rounding rule; compare with the different result from rounding each charge separately.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Exact representation does not eliminate the need for currency, rounding and overflow policies. Do not mix settlement currency or round silently in multiplication.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Repository reference](../../../../../../../examples/ecom/src/commercial_units.telos); locate `fn exactChargesRoundOnceAfterAggregation` (line 132).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
