# Persistent runtime-sized vector

## Naming problem

The existing `Vector<T,N>` is an immutable sequence whose exact static extent is part of the type. That is valuable and should remain unchanged.

A runtime-sized persistent indexed sequence therefore needs a distinct name.

Working names:

- `PersistentVector<T>` — clearest semantics, somewhat long;
- `PVector<T>` — concise but less descriptive;
- `TrieVector<T>` — exposes representation too strongly.

Use `PersistentVector<T>` in planning until naming is ratified.

## Role

A persistent runtime-sized sequence with:

- O(1)-ish indexed lookup/update (`O(log_32 n)`);
- amortized O(1) append;
- structural sharing;
- efficient iteration;
- mutable/transient builder for bulk construction.

## Why this is a real gap

Current families:

- `List<T>` — runtime-sized mutable identity;
- `Array<T>` — fixed-size mutable identity;
- `Vector<T,N>` — immutable exact static extent;
- `Slice<T>` — read-only contiguous view;
- no runtime-sized persistent indexed sequence.

## Proposed public surface

```telos
export class PersistentVector<T> is Value {
  Self() -> PersistentVector<T>
  size -> Int
  isEmpty -> Bool
  get(_ index:Int) -> Option<T>
  [_ index:Int] -> T
  appending(_ value:T) -> PersistentVector<T>
  setting(_ value:T, at index:Int) -> PersistentVector<T>
  removingLast -> PersistentVector<T>
  last -> Option<T>
  iter -> PersistentVectorIter<T>
  thaw -> MutPersistentVector<T>
}
```

Mutable peer:

```telos
MutPersistentVector<T>
  append
  set
  popLast
  freeze
```

## Representation

Classic wide persistent vector with branch factor 32:

```text
PersistentVector
  size
  shift
  root
  tail

internal nodes
  FrozenStorage<NodeOrValue> length <= 32

tail
  FrozenStorage<T> length <= 32
```

Using 5-bit chunks of index for branch selection is attractive if Int bit operations are already efficient.

## Why 32-way

- shallow trees;
- aligns with BTree candidate storage capacities;
- good reuse of FrozenStorage;
- widely understood persistent-vector design.

Branch factor remains internal tuning, not public type identity.

## Append

Append into tail while tail has room.

When tail reaches 32:

1. promote full tail into tree;
2. path-copy rightmost branch;
3. increase root height when capacity overflows;
4. start one-element new tail.

## Indexed update

Tail index updates copy tail only.

Tree updates copy one node per level.

## Pop

Remove from tail while >1.

When tail becomes empty:

- pull new tail from rightmost tree leaf;
- path-copy removal spine;
- reduce root height if only one top child remains.

## Iteration

Do not call `get(i)` for every element if that repeats tree descent.

Iterator should traverse leaf chunks in order, then tail, using O(height) stack/cursor state.

## Mutable/transient peer

Correctness-first peer may wrap persistent value, matching MutBTreeMap strategy.

Optimized peer can use exclusive mutable nodes plus a mutable tail.

Do not introduce owner tokens/epoch mutation tricks until Telos alias semantics can express them safely.

## Storage assistance

Reuses C02:

- FrozenStorage;
- BoundedStorage for transient nodes/tail;
- copy-freeze baseline;
- possible consuming seal later.

No native PersistentVector algorithm.

## Compiler assistance

- bounds-check elimination for index decomposition;
- final getter projection;
- scalar replacement for path helper products;
- tail fast-path inlining;
- primitive Int bit extraction specialization;
- leaf-chunk iterator devirtualization.

## Static evaluation

A source-defined persistent vector is a strong static-evaluator target for compiler tables and parser data.

Do not confuse runtime length with static `Vector<T,N>` extent.

## Interoperability

Conversions:

```text
List<T>.freezePersistent?     // naming deferred
PersistentVector<T>.toList
PersistentVector<T>.thaw
Vector<T,N> -> PersistentVector<T>
```

Do not make ordinary `Vector<T,N>` construction silently erase N.

## Tests

- every size around 0/1/31/32/33/1023/1024/1025;
- append/update/pop historical versions;
- negative-index policy if adopted;
- iteration equals List model;
- GC with object values;
- freeze/thaw isolation;
- structural invariant validation.

## Performance probes

- append throughput;
- random lookup;
- random persistent update;
- version-chain retained memory;
- full scan;
- bulk mutable build + freeze;
- compare against List for mutable workloads and host persistent vector only as reference.
