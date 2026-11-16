# `Bijection<K,V>`

`Bijection<K,V>` is a persistent immutable finite partial bijection between
keys and values. It maintains dual persistent hash roots and guarantees
`forward[k] == v` if and only if `reverse[v] == k`.

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty bijection. |
| `from<I>(_ source: I) -> Self` | Construct from unique labeled `(key: K, value: V)` entries in source order. |
| `size -> Int` | Number of associations. |
| `get(_ key: K) -> Option<V>` | Value for a key, or `None`. |
| `[_ key: K] -> V` | Strict subscript lookup; missing key raises `KeyError`. |
| `keyFor(_ value: V) -> Option<K>` | Reverse lookup key for value in O(1), or `None`. |
| `containsKey(_ key: K) -> Bool` | Whether key is present. |
| `containsValue(_ value: V) -> Bool` | Whether value is present. |
| `associating(_ key: K, _ value: V) -> Self` | Strict persistent association; idempotent if `(k, v)` exists; raises `BijectionConflictError` if `k` or `v` is already mapped to a different counterpart. |
| `removingKey(_ key: K) -> Self` | Return new Bijection with association for `key` removed; absence is identity. |
| `removingValue(_ value: V) -> Self` | Return new Bijection with association for `value` removed; absence is identity. |
| `inverse -> Bijection<V,K>` | O(1) root swap producing inverse bijection. |
| `==(_ other: Dynamic) -> Bool` | Extensional mapping equality: identical size and identical associations. |
| `hash -> Int` | Order-independent directional association hash. |
| `iter -> BijectionIter<K,V>` | Lazy iterator over labeled `(key: K, value: V)` tuples. |
| `keys -> Array<K>` | Snapshot array of forward keys. |
| `values -> Array<V>` | Snapshot array of forward values. |

`BijectionConflictError` is raised when an association would assign an
existing key or value to a different counterpart. Failed associations leave
the original bijection unchanged.

## When to use a Bijection

A Bijection is appropriate when uniqueness must hold in both directions, such
as a table of one-to-one aliases: one key cannot name two values, and one value
cannot belong to two keys. A [`Map<K,V>`](Map.md) enforces unique keys but
allows several keys to share a value. `inverse` swaps the two lookup directions
without changing the logical associations.
