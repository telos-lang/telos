# `MutSet<T>`

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

`MutSet<T>` is the identity-bearing mutable peer of
[`Set<T>`](Set.md).

```telos
native class MutSet<T |= Hash> is Object
```

It uses the same canonical key relation as Set while updating membership in
place.

## Mutation

`insert`, `remove`, and `clear` mutate the set. Duplicate insertion and
removal of an absent member are semantic no-ops. `clone` returns an
independent mutable copy; `freeze` returns a persistent Set without changing
member representatives or encounter order.

## Iteration

Active iterators are fail-fast on observable structural mutation. Once
exhaustion has been observed, later mutations do not revive the iterator.

## Equality and hashing

MutSet structural equality compares membership through canonical key
equivalence and ignores allocation identity/encounter order.

MutSet never conforms to `Hash`.
