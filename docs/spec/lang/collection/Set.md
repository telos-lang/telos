# `Set<T>`

Status: **authoritative for Telos NEXT**, amended 2026-11-16.

`Set<T>` is the persistent immutable hash-set value.

```telos
native class Set<T |= Hash> is Value
```

Membership is defined by the canonical key-equivalence/hash evidence carried by
`Hash<T>`, not by substituting ordinary `==`.

## Persistent operations

`Set()` constructs the empty set. `adding(value)` and `removing(value)`
return persistent set values. Inserting a value equivalent to an existing
member preserves the original stored representative and encounter position.

Set algebra includes union, intersection, difference, symmetric difference,
subset/superset tests, and disjointness.

## Lookup and iteration

`get(query: Any) -> Option<T>` returns the stored representative for the
query's key-equivalence class. Queries outside T's key domain miss.

`SetIter<T>` traverses members in first-insertion encounter order. Encounter
order is deterministic but does not affect extensional set equality.

## Equality and hash

Set equality is by exact applied type and membership under the canonical key
relation. It is independent of encounter order and the concrete representative
retained for an equivalent key class.

Set hashing is likewise order-independent and representative-independent.

## Mutable peer

The identity-bearing mutable peer is [`MutSet<T>`](MutSet.md).

This specification supersedes the older description of `Set` itself as a
mutable collection.
