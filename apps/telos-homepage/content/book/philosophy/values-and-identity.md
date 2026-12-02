# Values and identity

**PHI-02 · Foundational philosophy · Draft, source-backed; examples unverified**

Use values to describe what something is; use identity-bearing objects when the program must refer to the same evolving entity or operational resource. This distinction concerns observable semantics, not whether the runtime allocates memory.

## The nominal strata at a glance

![Selected nominal class tower showing Object and Value strata](../visuals/gallery/class-tower.diagram.svg)

The nominal hierarchy distinguishes allocation identity from value semantics; the Value branch includes opaque values as well as transparent Data. See the [parallel metaclass view](../visuals/gallery/README.md#classmetaclass-correspondence) for the class-object relationship.

## Value semantics

A Telos product data declaration is a nominal, transparent, shallowly immutable Value. Its exact applied type and complete structural component values determine its semantic identity. A new allocation does not give an otherwise identical data value a new observable allocation identity.

In the commerce example StockBalance describes a state of stock at a warehouse. Reserve, ship and release produce alternative StockBalance values instead of changing the structural bindings of an existing one. A domain operation can therefore retain the previous state for comparison, audit or simulation.

From [inventory.telos](../../../../../examples/ecom/src/inventory.telos):

```telos
reserve(_ quantity: Quantity<Piece>) -> Option<StockBalance> {
  if quantity.units <= 0 or quantity.units > available.units { return None }
  Some(StockBalance(product, warehouse, onHand, reserved.plus(quantity)))
}
```

This is an excerpt of the inherent implementation; it is not a standalone file. The returned value encodes either a valid next state or the absence of a valid reservation.

## Identity-bearing behavior

A live database connection, cursor, scheduler or mutable repository often has a different semantic responsibility. It represents an ongoing interaction or shared state, not simply a snapshot of its fields. Identity is useful when two references must observe a common operational history.

A class can also implement a value-oriented interface; the consumer should depend on the guarantees it actually needs. Conversely a data product may hold an object reference. Its structural binding cannot be replaced, but that does not make the referenced object immutable.

| Question | Prefer data | Prefer identity-bearing class |
|---|---|---|
| What is the meaningful state? | Complete domain components | Ongoing operational state |
| Is allocation identity semantically significant? | No | Often yes |
| How are state transitions expressed? | New value | Controlled mutation |
| Is sharing safe without additional assumptions? | Only to the extent components and laws permit | Requires lifecycle/concurrency policy |
| Typical examples | Money, order snapshot, AST | Cursor, connection, live registry |

## Do not confuse semantics with implementation

Persistent values can share storage. A compiler can eliminate allocations, but the language does not promise that all data declarations are allocation-free. An identity-bearing object need not be mutable in every aspect. A data component need not be publicly projectable; private access and reflection authority remain meaningful.

Product data cannot gain nonstructural instance state through an impl. A cached or lazily initialized operational representation therefore needs an appropriate object or other separately modeled mechanism rather than hidden semantic storage in a product.

## Design exercise

For an order processing system, distinguish the immutable order snapshot, the repository storing snapshots, a transaction participating in a database session, and the value returned by a query. Avoid giving all four the same mutable object model merely because they appear in one subsystem.

References: [data model](../../../../../docs/spec/lang/product/model.md), [class tower](../../../../../docs/spec/lang/objects/class-tower.md), [values](../../../../../docs/spec/lang/objects/values.md), [validated construction](../patterns/domain/validated-construction.md).
