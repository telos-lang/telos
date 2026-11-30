# Collection family model

## Naming

Use names that communicate ordering semantics explicitly:

- `Map` / `MutMap`: hash-keyed, insertion encounter order.
- `BTreeMap` / `MutBTreeMap`: total-order keyed, sorted iteration.
- `Set` / `MutSet`: hash-keyed sets.
- `BTreeSet` / `MutBTreeSet`: sorted sets.
- `OrderedSet`: existing positional/reorderable collection; unchanged.

Do not use “OrderedMap” for BTreeMap while “ordered” elsewhere can mean insertion or positional order.

## API alignment

Where semantics are shared, keep selector shapes aligned with Map:

| Hash Map | BTreeMap target | Notes |
| --- | --- | --- |
| `size` | `size` | O(1) |
| `get(query)` | `get(key)` / possibly query form | ordering-domain policy needs spec |
| `containsKey` | `containsKey` | Equal under retained order |
| `setting(value, for: key)` | same | persistent |
| `removing(key)` | same | persistent |
| `set/insert` mutable forms | analogous | preserve representative |
| `iter` | `iter` | sorted rather than encounter order |
| `Collect` | `Collect` | mutable builder preferred |

Sorted-only additions:

- `firstEntry`;
- `lastEntry`;
- `lowerBound`;
- `upperBound`;
- range iterator;
- optional split operations later.

## Persistent/mutable conversions

Desired shape:

```text
MutBTreeMap.freeze -> BTreeMap
BTreeMap.thaw/from -> MutBTreeMap
```

Exact selector names should align with existing collection conventions after searching all peers.

The first implementation may copy on freeze. Zero-copy transfer is an optimization, not semantic acceptance criteria.

## Entry representation

Public iteration item should be compatible with the existing tuple/record style, likely:

```telos
(key: K, value: V)
```

Internal representation should not require allocating one tuple per stored entry. The compiler/native storage can keep keys and values separately or interleaved while materializing iteration items at the public boundary.

## Equality

Persistent map equality should be content-based and tree-shape independent, conditional on appropriate value equality evidence.

Questions to settle:

- exact applied-type requirement, as current Map uses;
- whether key comparison uses retained ordering Equal while values use ordinary Eq;
- whether BTreeMap is Hashable when K and V are Hash, and if so whether hash is order-sensitive or mapping-content based.

Recommendation: defer `Hash` conformance until the basic sorted family is correct. Do not let hash semantics complicate checkpoint 1.

Mutable peer should never conform to Hash.

## Collect

For persistent BTreeMap, avoid:

```text
result = empty persistent map
for entry:
  result = result.setting(...)
```

as the long-term implementation for large input.

Preferred:

1. accumulate into `MutBTreeMap`;
2. freeze once.

For a sorted source, later add a direct bulk builder.

## Range API

Start with unambiguous primitives:

- `lowerBound(key)`;
- `upperBound(key)`.

Then build range iteration using Telos's established `Range`/bound vocabulary only after type compatibility is clear.

Do not force numeric Range semantics onto arbitrary ordered keys.

## Error behavior

Most B-tree operations should not fail for a valid `K` value.

Potential errors belong at:

- invalid explicit range bounds;
- resource limits/allocation failures according to VM policy;
- mutable iterator concurrent mutation;
- a future checked sorted-input constructor receiving unsorted input.

Missing `Ord` is a compile-time evidence error, never a runtime “key not comparable” condition for the canonical type.
