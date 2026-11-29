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

## 5. Reflection

Knowing that a root is `Sum` or an exact variant is `Product` does not authorize
exposure of private variant names or payload structure.

Variant descriptors and viewer-relative sum metadata must obey the same no-authority-
amplification rule as product reflection.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BRACED-CLASSIFY` | Component bodies are unordered products; variant bodies are sums. |
| `DATA-NO-VARIANT-COMPONENT-MIX` | One data body cannot mix variants and unordered components. |
| `SUM-PRODUCT-DISJOINT` | Sum roots and product declarations have distinct structural classification. |
| `VARIANT-PRODUCT` | Exact variant payloads obey product state laws. |
| `SUM-AUTHORITY` | Classification does not grant private variant/payload observation. |
