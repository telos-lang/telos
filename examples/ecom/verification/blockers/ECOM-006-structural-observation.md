# ECOM-006 — Viewer-scoped structural observation not exposed

- Priority: P0
- Status: Source-confirmed
- Owner area: Universe / reflection
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The imported StructuralObservation declaration is absent from structural.telos, which still describes Product::Shape, OrderedProduct::Entries and Sum::Variants as associated metadata. TypeDescriptor declares surface(viewedFrom:) and isSubtype(of:, viewedFrom:) but not structural(viewedFrom:). This is a direct source/API conflict.
Evidence: `packages/universe/src/reflect/structural.telos`, `packages/universe/src/reflect/type_descriptor.telos::impl TypeDescriptor`. Contract: `docs/spec/lang/reflection/structural.md` §§3–5 and `authority.md`.
Affected: schema.telos import and observe; exactVariantAndSumHaveDifferentStructuralClassification.

## Minimal probe or reproduction target

```text
let descriptor = TypeDescriptor.reflect<Offering>()
let observation = descriptor.structural(viewedFrom: __module__)
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Expose StructuralObservation and root structural requirements/variants, preserving distinct root and exact-variant identities. Keep global classification independent from viewer-scoped shape observation. Verify Offering has three public root requirements and four cases, exact Physical is a product, and hidden slots/private components do not leak via weaker viewer or cache.
