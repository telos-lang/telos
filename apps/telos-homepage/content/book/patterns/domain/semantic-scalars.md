# Semantic scalar types

**D01 · Domain modeling · Draft, source-backed; examples unverified**

## Intent

Represent values with the same underlying representation but different domain meanings as distinct types. Make accidental interchange a type error instead of relying on caller discipline.

## Motivation

A warehouse and a product can both be identified by an integer. A function that accepts two raw integers does not communicate whether they can be interchanged. Labels communicate roles to the reader but cannot prevent a caller from supplying an integer from an unrelated domain.

## Telos solution

The commerce foundation declares nominal scalar values:

```telos
export data OrderId(_ value: Int)
```

```telos
export data CustomerId(_ value: Int)
```

These declarations create distinct exact applied data types. Use individual types when the domain needs independent behavior and when the type's meaning deserves a direct name.

When many identifiers share the same operation set, an indexed generic value can reduce repetition:

```telos
export data EntityId<E: Type>(_ value: Int)
```

The type argument E remains part of exact type identity even though the representation contains only an integer. For example, EntityId<ProductKey> and EntityId<WarehouseKey> are distinct. The application need not store a separate runtime discriminator as a structural component merely to preserve this distinction.

## A negative contract

The existing [nominal-id.telos](../../../../../../examples/ecom/verification/negative/nominal-id.telos) fixture expresses the intended rejection:

```telos compile_fail
from ecom.foundation import EntityId, ProductKey, WarehouseKey

fn reject(_ product: EntityId<ProductKey>) -> EntityId<WarehouseKey> {
  product // ERROR: distinct entity key types
}
```

The error must be attributable to the incompatible nominal type, not to a missing dependency, malformed program or unrelated compiler failure. No passing diagnostic receipt is attached yet.

## Trade-offs and responsibilities

A nominal ID prevents accidental interchange but does not prove that the identified entity exists. Construction may still accept an arbitrary integer. If existence, format or authenticity is required, provide validation or a trusted lookup boundary. Decide whether ordinary equality is sufficient or a stronger key-equivalence/hash contract is needed for storage.

Avoid creating a generic tag for every concept if the resulting types become difficult to read or require distinct invariants. A separately named type often communicates domain intent more clearly.

Do not infer representation cost from nominal typing. The language describes semantic identity; boxing and scalar replacement are implementation concerns.

## Source and verification

Positive declarations: [foundation.telos](../../../../../../examples/ecom/src/foundation.telos).
Negative example: [nominal-id.telos](../../../../../../examples/ecom/verification/negative/nominal-id.telos).
Normative source: [product model](../../../../../../docs/spec/lang/product/model.md), [generic constraints](../../../../../../docs/spec/lang/typing/generic-constraints.md).
Related: [validated construction](validated-construction.md), [meaning before representation](../../philosophy/meaning-before-representation.md).
