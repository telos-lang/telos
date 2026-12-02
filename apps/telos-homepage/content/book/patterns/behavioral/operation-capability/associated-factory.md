# Associated Factory

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Acquire a constructor-like or parse operation from an owner for later typed use.

## Design

Use associated family acquisition for a selector on the appropriate owner/class object, preserving the associated receiver domain and full invocation shape. Consult associated-family rules rather than assuming it is an unbound instance operation.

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
fn associatedVariantConstructionPreservesType() -> Unit {
  let some = &Option<Money>::Some(_)
  let none = &Option<Money>::None
  let value: Option<Money> = some(Money(1250))
  match value {
    Some(amount) => expectEqual(amount.minorUnits, 1250)
    None => expect(false)
  }
  match none.value {
    Some(_) => expect(false)
    None => expect(true)
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Option<Money> Some constructor produces Money(1250); None.value remains None.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

An acquired parse or factory operation produces the declared value type; a mismatched owner or selector fails acquisition.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Associated families differ from instance-bound and unbound families. A direct factory call is simpler when acquisition is unnecessary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-callables.md)
- [Repository reference](../../../../../../../docs/spec/lang/dispatch/associated-family.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
