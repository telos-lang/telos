# Proposed production source layout

The source drafts under `../../source/universe/collection/` mirror intended production modules. They are not currently part of the Universe package.

## First landing

```text
packages/universe/src/collection/
  btree_storage.telos
  btree_order.telos
  btree_map.telos
  mutable_btree_map.telos
  btree_set.telos
```

Collection root additions:

```telos
expose .btree_map
expose .mutable_btree_map
expose .btree_set

export (BTreeMap, BTreeMapIter, BTreeMapRangeIter) from .btree_map
export (MutBTreeMap, MutBTreeMapIter) from .mutable_btree_map
export (BTreeSet, BTreeSetIter, MutBTreeSet, MutBTreeSetIter) from .btree_set
```

Whether storage/order modules are exposed even module-internally depends on Telos module visibility support at implementation time. If cross-module private access is awkward, place internal helper types in `btree_map.telos` initially and split only after correctness.

## Runtime ownership

Proposed Rust paths if C01/C02 require new native support:

```text
telos-core/src/heap/frozen_storage.rs
telos-core/src/heap/bounded_storage.rs       # may reuse/extend buffer.rs instead
telos-core/src/primitive/frozen_storage.rs
telos-core/src/primitive/bounded_storage.rs
telos-core/src/primitive/frozen_order.rs
```

Before creating new heap kinds, investigate whether `BufferObject` and existing immutable sequence storage can be generalized without duplicating storage containers.

## Semantic/compiler ownership

If `FrozenOrder` is a real retained trait capability rather than a pure runtime helper, expected owning paths are not the primitive module alone. The implementation must trace:

```text
trait evidence / conformance
  -> semantic lowering product
  -> artifact serialization
  -> runtime capability materialization
  -> compiler invocation specialization
```

Do not implement `FrozenOrder.capture()` as an isolated primitive that re-resolves methods independently from canonical semantic evidence.

## Tests

Proposed eventual ownership:

```text
packages/universe/tests/ or canonical Universe test package
  btree_map_test.telos
  mutable_btree_map_test.telos
  btree_set_test.telos

telos-core tests
  storage bounds/freeze/GC
  FrozenOrder runtime activation

telos-semantic tests
  stable trait evidence construction

compiler tests
  frozen-order invocation specialization
  product temporary scalar replacement
```

Follow the live testing layout at implementation time rather than creating a new test root from this document alone.
