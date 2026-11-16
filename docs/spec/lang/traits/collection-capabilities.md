# Collection capabilities

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: generic collection construction through `Collect` and the
trait bounds required by the canonical hash collections.

## `Collect`

```telos
trait Collect {
  type Item

  Self.collect<I>(_ source: I) -> Self
    where I |= Iterate<Item = Self::Item>
}
```

`Collect` constructs a collection from a typed iterable source. Construction
is class-side behavior and preserves the collection's declared item type.

Current Universe implementations include collection-specific conformances such
as `List<T>`, `Map<K,V>`, `Set<T>`, and their peers.

## Hash collection bounds

The canonical hash-backed families require explicit `Hash` evidence on their
key/member type. The persistent/mutable pairs are:

```telos
Map<K |= Hash, V>       MutMap<K |= Hash, V>
Set<T |= Hash>          MutSet<T |= Hash>
```

The bound is part of the applied type contract. Wrappers that expose one of
these families must restate the evidence they require; Telos does not invent
implied generic bounds.

The key relation itself is specified by
[Hashing and key equivalence](hashing.md).

## Mutable versus persistent peers

`Map` and `Set` are immutable persistent `Value` collections.
`MutMap` and `MutSet` are mutable identity-bearing `Object` peers. A
`freeze` operation may produce the corresponding persistent value without
changing key semantics.

This distinction is normative and supersedes older collection prose that
described `Map` and `Set` themselves as mutable.
