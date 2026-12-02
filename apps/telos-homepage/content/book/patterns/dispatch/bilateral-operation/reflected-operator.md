# Reflected Operator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Support a meaningful reversed multiplication without assuming that left and right capabilities are interchangeable.

## Design

Define Mul<B> on A and RMul<A> on B according to the appropriate route orientation and associated output. The ecom tariff functions separately request direct and reflected evidence.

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

Expected assertions (not observed): reflectedTariffProduct projects RMul<A>::Output; mass times rate equals rate times mass, numerator 50000.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A tariff and compatible quantity in each supported orientation produce equivalent exact charge if the domain specifies that law.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Commutativity is not automatic. Define reflected semantics explicitly; avoid symmetric operators for direction-sensitive actions.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/bilateral-operators.md)
- [Repository reference](../../../../../../../examples/ecom/src/commercial_units.telos); locate `export const fn reflectedTariffProduct` (line 101).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
