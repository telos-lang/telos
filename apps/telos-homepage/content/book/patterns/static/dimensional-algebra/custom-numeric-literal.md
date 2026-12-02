# Custom Numeric Literal

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Make domain-specific numeric expressions read naturally while retaining their exact types.

## Design

Use a binding-backed suffix callable such as usdPerKg or a supported measure suffix. The coefficient's lexical numeric type must be admitted by that callable; ordinary lexical resolution and shadowing still apply.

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
fn commercialSuffixCallsRetainValueClassifiers() -> Unit {
  let amount: FiscalAmount<Currency::USD> = 20usd
  expectEqual(amount.plus(75usdCents).minorUnits, 2075)
  expectEqual(operationalMoney(20usd).minorUnits, 2000)
  expect(5eur.currency === Currency::EUR)
  expectEqual(10usdPerKg.minorUnitsPerKg.numerator, usdPerKg(10).minorUnitsPerKg.numerator)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): 20usd plus 75usdCents yields 2075; 5eur retains EUR; suffix and function agree.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A compatible coefficient yields the intended quantity or tariff. A noncallable suffix binding, wrong coefficient domain or non-const callable in static context triggers the intended failure.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A suffix is not an implicit unit conversion or arbitrary string parser. Verify current lexer and static evaluator coverage before asserting execution.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Repository reference](../../../../../../../examples/ecom/src/literal_resolution.telos); locate `fn bindingBackedSuffixIsExactlyAnOrdinaryCall` (line 22).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
