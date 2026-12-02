# Product Mirror

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Inspect structural coordinates of a nominal product under a viewer's authority.

## Design

Use the semantic descriptor's structural observation with an explicit viewer. Distinguish product components from arbitrary getters and hidden backing slots. A root sum's common contract is not itself a product layout.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../examples/ecom/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../examples/ecom/src/schema.telos)
- [Package implementation modules](../../../../../../../examples/ecom/src)
- [testkit dependency](../../../../../../../packages/testkit)
- [measure dependency](../../../../../../../packages/measure)
- [hypothesis dependency](../../../../../../../packages/hypothesis)

```telos
@test
fn exactVariantAndSumHaveDifferentStructuralClassification() -> Unit {
  let offering: Offering = Physical(EntityId<ProductKey>(9), "Kit", Money(200), 500)
  let variant = schemaOf(offering, name: "physical")
  let root = schemaFor<Offering>(name: "offerings")
  expect(variant.descriptor != root.descriptor)
  match observe(variant, viewedFrom: __module__) {
    Product(_, _) => expect(true)
    _ => expect(false)
  }
  match observe(root, viewedFrom: __module__) {
    Sum(requirements, variants) => {
      expectEqual(requirements.size, 3)
      expectEqual(variants.size, 4)
    }
    _ => expect(false)
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): Variant is Product; root is Sum with three requirements and four variants.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

An authorized component appears in the observation; a hidden slot is not exposed. An exact variant and its sum root have distinct structural classifications.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A mirror is not a serialization API or an unrestricted memory inspector. Use explicit export for stable public schemas.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/reflection/metadata.md)
- [Repository reference](../../../../../../../examples/ecom/src/schema.telos); locate `export fn observe` (line 21).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
