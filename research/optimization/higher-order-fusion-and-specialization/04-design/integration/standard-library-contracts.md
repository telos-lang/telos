# Standard-library contracts for HOF and fusion

State: source-backed research synthesis, not a ratified compiler contract.

## Canonical semantic split

Telos exposes two different collection semantics that must remain distinct.

### Lazy Iter

`Iter` is an explicit cursor protocol:

```text
next -> Option<Item>
```

Its adapters are lazy and preserve source order. Existing fixtures prove construction does not execute callbacks and `take(0)` does not consume upstream.

This is the primary HOF fusion lane.

### Eager collection operations

Direct collection operations such as List.map are intentionally eager. Eliminating their intermediate collections requires a separate materialization/effect proof.

## Concrete source classes

### Vector — first qualification source

`Vector<T,N>` is immutable and statically dimensioned.

`VectorIter<T,N>` contains only:
- immutable Vector owner;
- mutable integer index.

Its next implementation performs length test, indexed load, index increment, and Some/None result.

This is the cleanest initial source because callback code cannot mutate the Vector and alter future traversal contents or length.

### List — later mutable-source qualification

`ListIter<T>` observes the live List on every step. Before exhaustion it re-reads `_values.size` and indexed storage. Once it observes end it sets `_done`, making exhaustion sticky.

A callback may therefore mutate a captured List and affect future iteration before exhaustion. Fusion must preserve this live-view behavior unless a stronger non-alias/mutation proof exists.

### Array

Array has fixed length but mutable elements. A callback may mutate later elements that the iterator has not yet read. Source loads must therefore remain in semantic order.

### Slice

Slice is read-only through its public API but may retain/view another owner. Treat source-stability as representation-specific until owner mutation semantics are proven.

### Range

Range is immutable but RangeIter performs first-step validation:
- lower bound must exist and be integral;
- upper bound, when present, must be integral;
- descending traversal is rejected;
- inclusivity affects exhaustion.

A specialized Range kernel must preserve exactly when these errors occur and the state transitions around first/next calls.

### Map/Set

MapIter and SetIter are native O(n) encounter-order cursors. Their public next results include Option and, for Map, entry product materialization.

T0047 already owns cached native traversal and removal of transient public products for compiler-proven nonescaping consumers.

## HOF/T0047 ownership boundary

HOF owns:
- proof of canonical adapter/terminal identities;
- higher-order callback target specialization;
- composition of map/filter/take/etc. into one logical consumer;
- effect/order/termination legality;
- choice between consumer-passing or internal Step lowering.

T0047 owns:
- source-specific native/trusted cursor kernels;
- removal of transient Some/tuple materialization when nonobservable;
- source-specific cursor allocation/representation work.

IASR owns:
- scalarization of adapter state, capture products and fold accumulators.

## First qualification order

1. Vector map/map/fold and filter/map/fold.
2. Range after exact first-step/error semantics are modeled.
3. List/Array with mutation-sensitive differential tests.
4. Map/Set using T0047 trusted cursor products.
5. zip/flatMap/nested pipelines after simple linear chains succeed.

No fused source kernel may bypass overridable Iter/Iterate behavior merely because a method is named next/iter. Admission requires canonical exact implementation authority.
