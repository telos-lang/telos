# Dimensional Algebra

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Represent physical, fiscal and affine domains in algebra.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Dimension and currency constraints](diagrams/static-dimensional-algebra-overview.diagram.svg)

Dimensions must match and the currency classifier remains part of the result.

## Representative design

Prevent physically incompatible operations at the type boundary.

Keep quantity's unit or dimension as an index and require compatible addition. Use commercial unit declarations and measure operators for dimensional algebra rather than manually treating every numeric value as a scalar.

## Guarantees and trade-offs

A unit marker alone does not perform scaling or model affine points; exact conversion and rounding remain explicit. Use a simple nominal Quantity<U> when only domain separation is needed; use measure algebra when unit composition is required.

## Representative walkthrough

Read [Unit-Indexed Quantity](unit-indexed-quantity.md) for the source-oriented design and expected demonstration. A compatible mass addition is admitted; mass plus duration is rejected by the intended typing rule. This is not an execution receipt.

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

Expected assertions (not observed): 50kg * 10usdPerKg settles to 50000 USD minor units; EUR stays EUR; 2h labor settles to 9000.

See [Unit-Indexed Quantity](unit-indexed-quantity.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Unit-Indexed Quantity | Mass versus time; incompatible addition rejected | [unit-indexed-quantity.md](unit-indexed-quantity.md) |
| Custom Numeric Literal | 50kg and 10usdPerKg; lexer/static gates | [custom-numeric-literal.md](custom-numeric-literal.md) |
| Exact Tariff Settlement | Rational exact charge then explicit rounding | [exact-tariff-settlement.md](exact-tariff-settlement.md) |
| Affine Point and Delta | Temperature point vs interval; reject point addition | [affine-point-and-delta.md](affine-point-and-delta.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/commercial_units.telos](../../../../../../../examples/ecom/src/commercial_units.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/type-level-domains.md](../../../../../../../docs/spec/lang/typing/type-level-domains.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: T04, T05.
