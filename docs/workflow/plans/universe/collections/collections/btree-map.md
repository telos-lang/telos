# BTreeMap developer/API plan

This file defines the intended developer surface. It is a planning contract, not yet normative Universe specification.

## Persistent map

Proposed core surface:

```telos
export class BTreeMap<K |= Ord, V> is Value {
  Self() -> BTreeMap<K, V>

  size -> Int
  isEmpty -> Bool

  get(_ key: K) -> Option<V>
  containsKey(_ key: K) -> Bool

  setting(_ value: V, for key: K) -> BTreeMap<K, V>
  removing(_ key: K) -> BTreeMap<K, V>

  firstEntry -> Option<(key: K, value: V)>
  lastEntry -> Option<(key: K, value: V)>
  lowerBound(_ key: K) -> Option<(key: K, value: V)>
  upperBound(_ key: K) -> Option<(key: K, value: V)>

  iter -> BTreeMapIter<K, V>
  entries(in interval: Interval<K>) -> BTreeMapRangeIter<K, V>

  thaw -> MutBTreeMap<K, V>
}
```

Exact imports/export spelling must follow the live repository when implemented.

## Why `get` takes K, not Any

Hash Map can accept `Any` queries because canonical `Hash<K>` evidence includes domain admission and can simply miss for values outside that domain.

A sorted map must compare the query against K values. The simplest sound developer contract is therefore `get(K)`.

Do not widen to `Any` merely to make the APIs textually identical. A future ordered-key evidence capability may support checked heterogeneous lookup, but that is a separate feature.

## Indexing

Once core behavior is stable, provide the same `Index<K>` ergonomics as Map where semantics align.

Index miss should use the established KeyError/Index conventions rather than invent a BTree-specific error.

## Persistent update semantics

`setting(value, for: key)`:

- absent equivalence class: stores key/value;
- Equal class: preserves stored key representative and replaces mapped value;
- replacement by an observationally identical value may return the receiver where Value semantics permit;
- topology is not observable.

`removing(key)`:

- present class: removes it;
- absent class: should return the receiver as a semantic no-op.

## Bound methods

`firstEntry` and `lastEntry` are O(log n) in the base representation unless cached. Do not promise O(1) before measuring whether cached extremal paths are worth update cost.

`lowerBound(key)` returns first entry `e` such that `e.key >= key` under retained ordering evidence.

`upperBound(key)` returns first entry `e` such that `e.key > key`.

## Range iteration

`Interval<K>` is a strong candidate for expressing range bounds because Universe already has included/excluded/unbounded generic bounds.

Important: the map must interpret Interval endpoints using the map's retained ordering evidence. It must not delegate to an Interval helper that initiates unrelated live comparisons.

Potential surface:

```telos
map.entries(in: Interval<K>.halfOpenRight(low, high))
```

Exact external-label syntax should follow current Telos conventions.

Complexity target: O(log n + k) for k yielded entries.

## Mutable peer

Proposed core surface:

```telos
export class MutBTreeMap<K |= Ord, V> is Object {
  Self() -> MutBTreeMap<K, V>

  size -> Int
  isEmpty -> Bool
  get(_ key: K) -> Option<V>
  containsKey(_ key: K) -> Bool

  insert(_ value: V, for key: K) -> Option<V>
  remove(_ key: K) -> Option<V>
  clear -> Unit

  firstEntry -> Option<(key: K, value: V)>
  lastEntry -> Option<(key: K, value: V)>
  lowerBound(_ key: K) -> Option<(key: K, value: V)>
  upperBound(_ key: K) -> Option<(key: K, value: V)>

  iter -> MutBTreeMapIter<K, V>
  freeze -> BTreeMap<K, V>
  clone -> MutBTreeMap<K, V>
}
```

## Collect

Both persistent and mutable peers should conform to `Collect` with item type `(key: K, value: V)` when generic constraints permit.

Persistent Collect should eventually build through mutable storage and freeze once rather than path-copy per source entry.

## Equality

Do not finalize Eq/Hash in the first source patch.

Questions that must be answered after C01:

- Can two maps created under different frozen ordering worlds compare equal?
- Is map equality defined only through public K/V Eq, or through each map's retained key evidence?
- How are differing key-class partitions handled?
- If Hash conformance is added, is it mapping-content based and independent of tree shape/order representation?

Until answered, correctness work should compare maps against a model through iteration/API results rather than relying on BTreeMap `==`.

## Static evaluation

No separate compile-time API is planned. If the source algorithms and retained evidence become statically eligible, ordinary BTreeMap operations may later evaluate statically under the general static-evaluation rules.

## Documentation examples

Final Universe docs should demonstrate:

1. sorted String keys;
2. range traversal;
3. persistent update preserving the old map;
4. mutable build + freeze;
5. choosing BTreeMap instead of Map for ordered/range workloads.
