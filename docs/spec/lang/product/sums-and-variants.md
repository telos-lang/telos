# Sums and exact-variant products

Status: **authoritative for the data/product boundary**, consolidated 2026-11-29.

This chapter records only the product relationships needed by the unified `data`
model. Sum matching, exhaustiveness, GADT applicability, and broader enum behavior
remain owned by their dedicated specifications.

## 1. Braced data classification

A braced `data` body containing component declarations is an unordered product.

A braced `data` body containing variant declarations is a closed sum:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

A declaration cannot mix product components and variants.

A braced declaration with no variants is an unordered product rather than a
zero-variant sum.

The sum root sits under `SumData` in the [class tower](../objects/class-tower.md).
Its variant set is declaration-closed. The detailed runtime identity and exact-case
rules remain in [Runtime Closed Sums and Cases](../objects/enums.md).

Each alternative has canonical semantic `VariantId` identity (owning declaration
and exact selector), distinct from its exact applied type, runtime variant class,
and physical payload or discriminant representation. Runtime reification uses
`TypeDescriptor::Variant(sumDescriptor, selector)` as specified by
[runtime typing](../reflection/runtime-typing.md).

## 2. Product and Sum classification

`Product` and `Sum` classify different structural shapes.

- a product declaration conforms to `Product`;
- a sum root conforms to `Sum`;
- an exact variant payload is itself a product and conforms to `Product`;
- a sum root does not become a product merely because each exact variant has a
  product payload;
- an exact variant does not become a sum merely because it belongs to one.

Classification is global. Authority affects structural observation, not whether the
classification holds.

## 3. Exact variant payloads

An exact variant's payload uses the same product-component model:

- payload state is structural;
- logical backing slots are immutable;
- projected payload components use final synthesized getters;
- slot-only payload components have no getter/decomposition projection;
- complete-state equality/hash includes the complete payload.

Variant-specific construction and pattern syntax remain governed by the sum
specification.

## 4. Sum behavior

Ordinary shared behavior for a sum root is declared through inherent `impl` unless
a separate sum-body specification explicitly permits inline root behavior.

Product declaration-body facilities do not implicitly extend sum-root bodies.

The current [closed-sum rules](../objects/enums.md) require variants-only sum
bodies. `enum` is not a declaration keyword; any `Enum` capability is separate
opt-in behavior. A sum declaration does not itself synthesize per-variant
reflective methods such as `isSome`, `index`, or `name`.

## 5. Reflection

Knowing that a root is `Sum` or an exact variant is `Product` does not authorize
exposure of private variant names or payload structure.

Variant descriptors and viewer-relative sum metadata must obey the same no-authority-
amplification rule as product reflection.

The structural [`Variant` descriptor](../structural/reflection.md#3-sum-capability)
describes the immediate payload shape, not semantic `VariantId`, an executable
variant class, or `TypeDescriptor::Variant`. Recursive payload types remain type
references. `Sum::Variants` preserves source declaration order, which does not
assign a stable ABI discriminant or persistent wire identifier.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BRACED-CLASSIFY` | Component bodies are unordered products; variant bodies are sums. |
| `DATA-NO-VARIANT-COMPONENT-MIX` | One data body cannot mix variants and unordered components. |
| `SUM-PRODUCT-DISJOINT` | Sum roots and product declarations have distinct structural classification. |
| `VARIANT-PRODUCT` | Exact variant payloads obey product state laws. |
| `SUM-AUTHORITY` | Classification does not grant private variant/payload observation. |
