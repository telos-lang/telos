# Unit-Indexed Quantity

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Prevent physically incompatible operations at the type boundary.

## Design

Keep quantity's unit or dimension as an index and require compatible addition. Use commercial unit declarations and measure operators for dimensional algebra rather than manually treating every numeric value as a scalar.

![Dimension and currency constraints](diagrams/static-dimensional-algebra-overview.diagram.svg)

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
fn mixedUnitAndCurrencySuffixesComposeInBothDirections() -> Unit {
  let mass = 50kg
  let rate = 10usdPerKg
  let forward: ExactCharge<Currency::USD> = rate * mass
  let reflected: ExactCharge<Currency::USD> = mass * rate
  expectEqual(forward.minorUnits.numerator, 50000)
  expectEqual(reflected.minorUnits.numerator, forward.minorUnits.numerator)
  expectEqual(referenceSettlement.minorUnits, 50000)
  expectEqual(referenceGenericDirect.minorUnits.numerator, 50000)
  expectEqual(referenceGenericReflected.minorUnits.numerator, 50000)
  expectEqual(tariffProduct(rate, mass).minorUnits.numerator, forward.minorUnits.numerator)
  expectEqual(reflectedTariffProduct(mass, rate).minorUnits.numerator, reflected.minorUnits.numerator)
  expectEqual(referenceCharge.minorUnits.denominator, 1)
  let euroCharge: ExactCharge<Currency::EUR> = mass * 10eurPerKg
  expectEqual(euroCharge.settled(rounding: HalfEven).minorUnits, 50000)
  expectEqual(referenceLabor.settled(rounding: HalfEven).minorUnits, 9000)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): 50kg * 10usdPerKg settles to 50000 USD minor units; EUR stays EUR; 2h labor settles to 9000.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A compatible mass addition is admitted; mass plus duration is rejected by the intended typing rule.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A unit marker alone does not perform scaling or model affine points; exact conversion and rounding remain explicit.

## Alternatives and trade-offs

Use a simple nominal Quantity<U> when only domain separation is needed; use measure algebra when unit composition is required.

## References

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Full repository source](../../../../../../../examples/ecom/src/commercial_units.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
