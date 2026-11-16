# `MutMap<K,V>`

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

`MutMap<K,V>` is the identity-bearing mutable peer of
[`Map<K,V>`](Map.md).

```telos
native class MutMap<K |= Hash, V> is Object
```

It uses the same canonical key-equivalence/hash witness and first-key
representative semantics as Map, but mutates storage in place.

## Mutation

Core operations include `insert`, `remove`, `clear`, bulk update/remove,
and merge. `clone` creates an independent mutable copy. `freeze` produces an
immutable Map with the same associations, representatives, and encounter order
without redefining key semantics.

## Iteration

MutMap iterators are fail-fast with respect to observable structural mutation.
A mutation version changes when the observable entry sequence changes.
Semantic no-ops do not advance it.

After an iterator has returned `None`, it remains exhausted even if the map is
later mutated.

## Equality and hashing

Where `V |= Eq`, MutMap may provide structural `Eq` using canonical key
equivalence and mapped-value equality.

MutMap does **not** conform to `Hash`: mutable contents are not a stable
hash-key witness.
