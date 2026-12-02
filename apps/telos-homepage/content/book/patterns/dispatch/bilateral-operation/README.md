# Bilateral Operation

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Model operand-sensitive operations and exact result relationships.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Direct and reflected multiplication](diagrams/dispatch-bilateral-operation-overview.diagram.svg)

Direct and reflected evidence project respective Output members; result agreement is a separate law.

## Representative design

Define an operation whose output depends on both input domains.

Associate the product of a mass tariff and mass quantity with a charge. Resolve the operator through the admitted left/right operand contracts and keep the output's dimension precise.

## Guarantees and trade-offs

Operator evidence is not a proof of numerical overflow, rounding correctness or commutativity. Use a named method when the operation is not naturally algebraic.

## Representative walkthrough

Read [Associated-Output Operator](associated-output-operator.md) for the source-oriented design and expected demonstration. A mass tariff multiplied by a mass yields a charge; multiplication by time does not satisfy the same route. This is not an execution receipt.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../examples/ecom/src/commercial_units.telos) and [package manifest](../../../../../../../examples/ecom/Archon.toml) for the dependency context. Selected test case:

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

Expected assertions (not observed): tariffProduct projects Mul<B>::Output; generic rate times 50kg yields numerator 50000.

See [Associated-Output Operator](associated-output-operator.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Associated-Output Operator | MassTariff × Quantity -> ExactCharge | [associated-output-operator.md](associated-output-operator.md) |
| Reflected Operator | RMul and direction; verify both operand orders | [reflected-operator.md](reflected-operator.md) |
| Ambiguous Operator | Competing arms rejected; explicit resolution | [ambiguous-operator.md](ambiguous-operator.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/commercial_units.telos](../../../../../../../examples/ecom/src/commercial_units.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/bilateral-operators.md](../../../../../../../docs/spec/lang/dispatch/bilateral-operators.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: M03.
