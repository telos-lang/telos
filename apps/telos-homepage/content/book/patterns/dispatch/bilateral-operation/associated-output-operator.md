# Associated-Output Operator

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Define an operation whose output depends on both input domains.

## Design

Associate the product of a mass tariff and mass quantity with a charge. Resolve the operator through the admitted left/right operand contracts and keep the output's dimension precise.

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

Expected assertions (not observed): tariffProduct projects Mul<B>::Output; generic rate times 50kg yields numerator 50000.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: A mass tariff multiplied by a mass yields a charge; multiplication by time does not satisfy the same route.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Operator evidence is not a proof of numerical overflow, rounding correctness or commutativity.

## Alternatives and trade-offs

Use a named method when the operation is not naturally algebraic.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/bilateral-operators.md)
- [Full repository source](../../../../../../../examples/ecom/src/commercial_units.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
