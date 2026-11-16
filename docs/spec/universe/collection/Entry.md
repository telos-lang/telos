# `Entry<K,V>`

Status: Proposed COLL006.C1.P9 target; not yet a current language contract.

The proposed `Entry<K,V>` is an immutable explicit key/value association:

```telos
data Entry<K, V>(
  _ key: K,
  _ value: V,
)
```

It is intended for APIs that need to construct or pass one association as a
value. It does not change the current item shape of mapping iterators; those
contracts remain owned by their collection types.

The proposed module owner, constructor surface, mapping API adoption, and
whether any mapping iterator should yield `Entry<K,V>` remain open in P9. Until
that work is accepted, programs must follow the current contracts of
[`Map<K,V>`](Map.md), [`IndexedDict<K,V>`](IndexedDict.md), and
[`Bijection<K,V>`](Bijection.md).

## Intended role

The proposal gives APIs a named value shape for one association, with the key
and value carried together. A pair can already be represented by the labeled
tuple `(key: K, value: V)` used by current mapping iterators. The proposed
type would make that association a distinct nominal value; it does not change
the tuple-based contracts or promise that current APIs accept `Entry`.
