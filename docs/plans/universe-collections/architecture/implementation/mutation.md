# Mutable map mutation and freeze specification

## Correctness-first C04 representation

The first `MutBTreeMap` may hold an immutable persistent root and replace it after each update while keeping mutable map identity/version state.

This is intentionally not the final performance target, but it allows:

- public mutable API to stabilize;
- iterator mutation semantics to be tested;
- freeze to be trivial and alias-safe;
- shared source tree algorithms.

Representation:

```text
_order: FrozenOrder<K>
mut _root: Option<BTreeNode<K,V>>
mut _size: Int
mut _mutationVersion: Int
```

Insert delegates to the same internal persistent insertion kernel, then updates root/size/version in the mutable receiver.

## Version events

Recommended exact contract:

| operation | version? |
| --- | --- |
| insert new class | +1 |
| replace mapped value with non-`===` value | +1 |
| replace with `===` value | unchanged |
| remove present key | +1 |
| remove absent key | unchanged |
| clear non-empty | +1 |
| clear empty | unchanged |

Reason: iterator items are `(key,value)`, so a value replacement changes the observable sequence even when tree topology does not change.

## Performance-stage mutable nodes

After correctness baseline, mutable map can use dedicated mutable nodes:

```text
MutBTreeNode
  keys: BoundedStorage<K>
  values: BoundedStorage<V>
  children: BoundedStorage<MutBTreeNode or node reference>
```

Do not mix immutable and mutable child references casually. Choose one of:

1. fully mutable tree owned by MutBTreeMap;
2. copy-on-write nodes with explicit uniqueness/refcount/ownership proof;
3. persistent-root representation retained if performance is sufficient.

Option 1 is the simplest high-performance target.

## Freeze

Correctness-first freeze converts every mutable node to immutable BTreeNode storage and returns BTreeMap sharing the same FrozenOrder.

If mutable map still uses immutable persistent roots, freeze may return a BTreeMap over that root directly.

Later zero-copy freeze requires a consuming/ownership-transfer proof. It is not assumed.

## Thaw

`BTreeMap.thaw`:

- creates independent mutable identity;
- retains same FrozenOrder relation;
- may initially keep same immutable root and copy-on-first-update;
- must not mutate storage reachable from original persistent map.

## Clone

`MutBTreeMap.clone`:

- new mutable identity;
- same key/value contents and retained order relation;
- no mutable node/storage alias that allows one clone's update to affect the other.
