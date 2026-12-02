# Schema Derivation

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Derive an authorized description of a domain product or closed sum without hand-maintaining a parallel string schema.

## Design

Reflect the exact semantic type and classify its structure. Project the visible component or case metadata under the viewer, preserving applied/static arguments and distinguishing exact variants from sum roots.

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
fn appliedEntityTypesDoNotCollapseToRawClass() -> Unit {
  let usd = schemaFor<Amount<USD>>(name: "USD balance")
  let eur = schemaFor<Amount<EUR>>(name: "EUR balance")
  let observed = schemaOf(Amount<USD>(12), name: "USD value")
  expect(usd.descriptor != eur.descriptor)
  expect(usd.descriptor == observed.descriptor)
  expectEqual(usd.descriptor.structuralHash, observed.descriptor.structuralHash)
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd examples/ecom
archon test
```

Expected assertions (not observed): USD and EUR descriptors differ; USD value descriptor and hash match static USD descriptor.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

An applied EntityId<ProductKey> remains distinct from EntityId<WarehouseKey>; hidden slots are excluded from unauthorized schema output.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Runtime getters and structural components are not synonymous. A wire schema still needs explicit naming, compatibility and versioning policy.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/reflection/structural.md)
- [Repository reference](../../../../../../../examples/ecom/src/schema.telos); locate `export fn schemaFor` (line 13).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
