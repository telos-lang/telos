# Phantom-Indexed Identifier

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Reuse one identifier representation and operation vocabulary while statically distinguishing many entity categories.

## Scenario

Inventory transfers carry both a product and warehouse identifier, which may happen to contain the same numeric value.

## Design

Parameterize EntityId by a type-domain marker. The marker is not a structural component; the exact applied type preserves its identity.

## Complete source

File: [main.telos](examples/phantom-indexed-identifier/main.telos). This standalone loose-source example uses only Universe; no external package dependencies.

```telos
data ProductKey()
data WarehouseKey()

data EntityId<E: Type>(_ value: Int)

data StockLocation(
  _ product: EntityId<ProductKey>,
  _ warehouse: EntityId<WarehouseKey>,
)

fn locate(
  _ product: EntityId<ProductKey>,
  at warehouse: EntityId<WarehouseKey>,
) -> StockLocation {
  StockLocation(product, warehouse)
}

let product = EntityId<ProductKey>(7)
let warehouse = EntityId<WarehouseKey>(7)
let location = locate(product, at: warehouse)

System.print("product: \(location.product.value)")
System.print("warehouse: \(location.warehouse.value)")
```

## Breakdown

### 1. Declare empty marker types

ProductKey and WarehouseKey name distinct type domains. No marker instance is stored in EntityId.

### 2. Retain the index

EntityId<E: Type> declares E as a type-domain parameter; it remains part of the exact applied type.

### 3. Express the relationship at use

StockLocation and locate state which index belongs to each role. The call label at makes the warehouse role readable, while the type makes accidental interchange invalid.

## Demonstration

From the repository root, using a compatible locally built developer interpreter:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/phantom-indexed-identifier/main.telos
```

Expected standard output (not an execution receipt):

```text
product: 7
warehouse: 7
```

## Negative or failure case

EntityId<ProductKey> and EntityId<WarehouseKey> are different exact applied types. A phantom parameter is not a license to erase the distinction.

File: [reject.telos](examples/phantom-indexed-identifier/reject.telos). Keep it separate from the positive program.

```telos compile_fail
data ProductKey()
data WarehouseKey()

data EntityId<E: Type>(_ value: Int)

fn reject(
  _ product: EntityId<ProductKey>,
) -> EntityId<WarehouseKey> {
  product // ERROR: distinct applied nominal types
}
```

```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/phantom-indexed-identifier/reject.telos
```

The intended semantic rejection must be distinguished from unrelated toolchain or parser failure.

## Guarantees and responsibilities

This does not imply a particular runtime memory layout, nor verify that IDs refer to existing records. A shared generic abstraction may become inappropriate if entity categories acquire incompatible invariants.

## Alternatives and trade-offs

Prefer the Nominal Identifier pattern for entities with independent operations. Use static value classifiers instead of marker types when the index is a value in a closed domain.

## Verification and references

Source-backed adaptation of [examples/ecom/src/foundation.telos](../../../../../../../examples/ecom/src/foundation.telos). The standalone example is newly authored, not a verbatim excerpt.

See [head chapter](README.md) and [example registry](../../../verification/examples.json).

- [product/model.md](../../../../../../../docs/spec/lang/product/model.md)
- [typing/type-level-domains.md](../../../../../../../docs/spec/lang/typing/type-level-domains.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
