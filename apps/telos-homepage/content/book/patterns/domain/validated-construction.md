# Validated construction and invariant-preserving transitions

**D03 · Domain modeling · Draft, source-backed; examples unverified**

## Intent

Make the construction and evolution of a domain value establish and preserve its invariants. Do not require every consumer to reconstruct the validation procedure.

## Example: inventory balances

A stock balance contains on-hand and reserved quantities. A valid balance must satisfy, within the intended arithmetic domain:

- On-hand quantity is nonnegative.
- Reserved quantity is nonnegative.
- Reserved quantity does not exceed on-hand quantity.
- Product and warehouse identifiers belong to their correct domains.

A public unconstrained constructor would admit invalid combinations. The commerce example makes the constructor private and supplies a factory with explicit failure.

From [inventory.telos](../../../../../../examples/ecom/src/inventory.telos):

```telos
export data StockBalance private(
  _ product: EntityId<ProductKey>,
  _ warehouse: EntityId<WarehouseKey>,
  _ onHand: Quantity<Piece>,
  _ reserved: Quantity<Piece>,
)
```

```telos
impl StockBalance {
  Self.open(_ product: EntityId<ProductKey>, at warehouse: EntityId<WarehouseKey>,
    quantity: Quantity<Piece>) -> Option<StockBalance> {
    if quantity.units < 0 { return None }
    Some(StockBalance(product, warehouse, quantity, Quantity<Piece>(0)))
  }

  available -> Quantity<Piece> = Quantity<Piece>(onHand.units - reserved.units)

  reserve(_ quantity: Quantity<Piece>) -> Option<StockBalance> {
    if quantity.units <= 0 or quantity.units > available.units { return None }
    Some(StockBalance(product, warehouse, onHand, reserved.plus(quantity)))
  }
}
```

The second block is a selected subset of the actual inherent implementation. Other transition methods remain in the source.

## Understand the transition

For a stock balance with 10 pieces on hand and 0 reserved:

| Action | On hand | Reserved | Available |
|---|---:|---:|---:|
| Open | 10 | 0 | 10 |
| Reserve 4 | 10 | 4 | 6 |
| Ship 4 | 6 | 0 | 6 |
| Attempt reserve 7 | no new balance | no new balance | 6 |

The old snapshot remains a valid description of its original state. The new snapshot is a separate value. This design enables pure transition reasoning and makes auditing or simulation easier.

The reservation method checks that the requested amount is positive and no greater than available. Assuming the input invariant and arithmetic does not overflow, adding that quantity preserves the reserved upper bound. That is a semantic argument; the compiler does not automatically verify the inequality.

## Where the guarantee stops

Private construction is useful only when all authorized construction paths preserve the invariant. Arithmetic overflow, deserialization, reflective construction authority, persistence updates and concurrent operations need their own review. An in-memory value transition does not atomically reserve real stock in a database. A shared repository may need a revision check or transaction.

Option communicates that a transition is unavailable. Use a domain Result if the caller needs to distinguish invalid quantity, insufficient stock or stale revision. Do not discard failure information just to make the API shorter.

## Verification

The source contains reservationPreservesStockInvariant, exercising open, reserve and ship. The [private-constructor fixture](../../../../../../examples/ecom/verification/negative/private-constructor.telos) attempts to construct an inconsistent balance externally. Both are registered verification targets, not current passing claims. Add boundary and generated cases for zero/negative quantities, maximum arithmetic values, and release/reserve sequences.

References: [construction](../../../../../../docs/spec/lang/product/construction.md), [product model](../../../../../../docs/spec/lang/product/model.md), [reflection authority](../../../../../../docs/spec/lang/reflection/authority.md).
Related: [values and identity](../../philosophy/values-and-identity.md), [semantic scalars](semantic-scalars.md).
