# `Map<K,V>`

Status: **authoritative for Telos NEXT**, amended 2026-11-16.

`Map<K,V>` is the persistent immutable hash-map value.

```telos
native class Map<K |= Hash, V> is Value
```

The key type is invariant and carries canonical `Hash<K>` evidence. Key
identity is the key-equivalence relation carried by that witness, not ordinary
`==`. Numeric keys therefore use the canonical SameValueZero-style key
relation described by [Hashing](../../lang/traits/hashing.md).

## Construction and updates

`Map()` constructs the canonical empty value for the exact applied type.

Persistent updates return another Map:

- `setting(value, for: key)` inserts or replaces an association;
- `removing(key)` removes a key class;
- `settingAll(source)` applies a typed entry source;
- `removingAll(source)` removes a typed key source;
- `merging(other)` and `merging(other, resolving:)` combine maps.

Replacing through a key equivalent to an existing key preserves the first
stored key representative and encounter position. If the replacement value is
`===` to the existing mapped value, the implementation may return the receiver
itself. Removing an absent key class is likewise a semantic no-op.

## Lookup

`get(query: Any) -> Option<V>` admits heterogeneous queries. The `Hash<K>`
witness first determines whether the query belongs to K's key domain. A value
outside that domain simply misses.

Subscript lookup through the `Index<K>` capability returns `V` and raises
`KeyError` on a miss.

## Iteration and encounter order

`MapIter<K,V>` traverses entries in first-key-insertion order. `keys` and
`values` project that traversal.

Encounter order is observable iteration/rendering state but is not extensional
map equality.

## Equality and hash

When `V |= Eq`, Map has extensional `Eq`: exact applied type and key/value
associations determine equality; encounter order and the particular stored
representative of a key-equivalence class do not.

Map's own `hash` is available only where the mapped value type supplies the
required `Hash` evidence. It is order-independent and representative-independent
within a key-equivalence class.

## Mutable peer

The identity-bearing mutable peer is [`MutMap<K,V>`](MutMap.md).

This specification supersedes the older description of `Map` itself as a
mutable collection.
