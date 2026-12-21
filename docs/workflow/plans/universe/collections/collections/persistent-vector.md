# Persistent runtime-sized vector

## Confirmed core collection

The existing `Vector<T,N>` is an immutable sequence whose exact static extent is part of the type. That is valuable and should remain unchanged.

A runtime-sized persistent indexed sequence therefore needs a distinct name.

The user explicitly confirmed `PersistentVector<T>` as a core Universe
collection, even where its functionality overlaps Array or Vector. Its defining
contract is persistent structural editing of runtime-sized sequences, not
immutability alone. Representation and production integration remain proposals.

## Role

A persistent runtime-sized sequence with:

- indexed lookup/update in O(log₃₂ n), constant for tail access;
- O(1) bounded tail append; O(log₃₂ n) worst-case promotion (do not promise asymptotic amortized O(1) for fixed fanout without a stronger proof);
- structural sharing;
- efficient iteration;
- mutable/transient builder for bulk construction.

## Why this is a real gap

Current families:

- `List<T>` — runtime-sized mutable identity;
- `Array<T>` — fixed runtime extent; ordinary runtime materialization permits element replacement, static materialization is frozen;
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

## Semantic contract (proposed)

- Persistence is shallow: old vectors retain element references/values and order;
  mutable payloads are not recursively frozen.
- `get` normalizes negative indexes once; direct `[]` rejects negative indexes.
  The functional `setting` draft currently normalizes negatives as an explicit
  proposal; mutable `set` requires canonical indexes under D031.
- No key representatives or retained Hash/Ord witnesses are needed for ordinary
  indexing. Do not infer semantic Eq/Hash conformance from the trie layout.
  Any equality/egal conformance must compare logical elements, not tree shape;
  conditional Hash is deferred pending the evidence and Value identity design.
- Immutable iterators retain the original vector; exhaustion is sticky. Mutable
  peer fail-fast policy remains subject to R003. Identical replacement, empty
  pop and empty clear are no-ops; invalid set fails without changing version.
- Freeze/thaw isolate sequence edits, not payload identity. Correctness-first
  wrapper freeze and thaw are O(1); later transient freeze may copy.
- Static evaluation is a later capability: runtime size is not a static type
  parameter; only admitted static values and portable frozen storage may be
  materialized. Mutable identity is not embedded as frozen persistent state.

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
- negative optional lookup, strict direct subscript and mutable set, and proposed functional setting normalization;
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
