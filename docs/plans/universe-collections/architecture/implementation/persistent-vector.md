# PersistentVector implementation specification

## Purpose

This is the implementation-grade companion to `collections/persistent-vector.md` and `source/universe/collection/persistent_vector.telos`.

It is a second major C02 consumer used to verify that runtime-sized frozen/bounded dense storage is collection-agnostic.

## Reference representation

```text
PersistentVector<T> Value
  size: Int
  height: Int
  root: Option<Node<T>>
  tail: FrozenStorage<T>       // 0..32

Node<T>
  Leaf(FrozenStorage<T>)       // promoted full chunks
  Branch(FrozenStorage<Node<T>>) // 1..32 children
```

Root tree contains values before `tailOffset = size - tail.size`.

## Structural identity and canonical state

Use a concrete product `data` declaration with a private primary constructor
and slot-only components, not an ordinary state-bearing class under `Value`.
The public zero-argument `Self.call()` creates a normalized empty state. Public
behavior must not expose the root, height or tail representation as components.

For a fixed nonzero logical length n, the unique normalized tail length is
`1 + ((n - 1) % 32)`; the promoted leaf count is `(n - 1) ~/ 32`. The root
has minimal height, every nonfinal child fills its radix span, and every
promoted leaf is full. Recursively these constraints determine the trie
geometry from length alone. Therefore structurally comparing the private
components is equivalent to comparing the logical sequence for the current
canonical representation, independent of edit history or allocation/sharing.

The VM must compare exact generic applications and the recursive sum/Option
payloads of the trie. P6 adds that worklist comparison for retained evidence.
Production promotion additionally requires compiler support for slot-only
state (including projection privacy), checked generic storage retention,
and cross-history fixtures at growth and collapse boundaries. Do not expose
internal representation as a workaround. Any future alternate layout must
preserve logical exactness, not merely match this physical geometry.

## Height convention

- Leaf root: height 1.
- Branch over leaves: height 2.
- Empty tree: height 0 and root None.

Each child of a branch at height H spans at most `32^(H-1)` logical values.

## Append correctness algorithm

### Tail not full

Copy tail into BoundedStorage(32), push, freeze.

### Tail full

Promote current tail as one full Leaf.

`pushLeaf(root,height,leaf)` recursively appends on the right edge.

At leaf height, appending another leaf returns `Overflow(existing,new)`.

At a branch:

1. recurse into last child;
2. Updated -> replace last child;
3. Overflow(left,right) -> replace last with left;
4. if branch has spare child slot, append right;
5. otherwise return Overflow(full-left-branch, singleton-right-branch).

Root overflow creates a new two-child branch and increments height.

## Indexed lookup

Tail indexes read directly.

For tree indexes:

```text
childSpan = 32^(height-1)
child = index ~/ childSpan
offset = index % childSpan
recurse(child,offset,height-1)
```

The root computes the span once and descent divides it by 32; recomputing the power at each level would cost O(height²) in the source baseline. C05 may strength-reduce this arithmetic to shifts/masks where Int lowering permits.

## Indexed persistent update

Path-copy one FrozenStorage node per level.

Tail update copies only tail.

Preserve receiver and all untouched nodes exactly.

## Pop / `removingLast`

The source draft now implements the complete persistent right-edge removal path:

1. tail length >1: copy tail minus last;
2. tail length ==1 and root exists: pull the rightmost promoted leaf into the new tail;
3. path-copy `removingRightmostLeaf` through the root's right spine;
4. collapse redundant one-child roots while decrementing height;
5. normalize the final element removal to canonical empty state.

The recursive invariant validator checks tree cardinality against `tailOffset` after these transitions.

## Iterator

The source draft now uses an O(n) promoted-leaf cursor rather than repeated indexed lookup.

State:

- LIFO pending-node stack;
- current `FrozenStorage<T>` leaf;
- leaf-local index;
- immutable tail + tail index;
- exhaustion flag.

Branch children are pushed right-to-left so a LIFO pop visits leaves in logical left-to-right order. Every trie node is expanded once; after all promoted leaves are exhausted the cursor yields the tail.

The stack can contain up to a bounded number of siblings per level, i.e. O(branch-factor × height), which is O(height) for fixed branch factor 32.

The old indexed-iteration algorithm remains useful conceptually as a differential model but no longer needs to be the production-bound source implementation.

## Mutable peer

The source draft now contains the C04-style correctness peer:

```text
MutPersistentVector<T>
  value: PersistentVector<T>
  mutationVersion: Int
```

Behavior:

- append commits one completed persistent result then advances the version;
- `set` with a `===`-identical value is a semantic no-op;
- empty `popLast` and empty `clear` are semantic no-ops;
- `freeze` is O(1) in this correctness representation;
- `thaw` creates an independent mutable identity with version 0;
- active iterators fail fast on mutation but exhausted iterators remain exhausted.

C05 candidate:

- exclusive mutable branch/leaf BoundedStorage;
- mutable tail;
- copy-freeze ordinary `freeze`;
- optional consuming seal only after ownership semantics.

The optimized representation must preserve the correctness peer's mutation/no-op/version behavior exactly.

## Invariants

Implement internal validator:

- size >= 0;
- empty => no root, empty tail, height 0;
- nonempty tail size 1..32;
- all promoted leaves are full; only the rightmost branch at each level may be sparse;
- every non-final child occupies its full radix span; a branch root has at least two children;
- branch child count 1..32;
- node depths match height;
- recursive tree element count == tailOffset;
- no mutable storage reachable from persistent nodes.

## Storage requirements

C02 must support:

- immutable empty storage;
- size/rawAt;
- thaw(capacity);
- rawSet/rawPush;
- freeze.

No vector-specific VM primitive is required for the reference implementation.

## Compiler assistance

- inline/final node pattern projections;
- strength-reduce `32^level`/division when safe;
- bounds-check elimination;
- scalarize push result variants;
- leaf-chunk cursor devirtualization/scalar replacement;
- static-evaluate closed vector construction.

## Tests

Boundary sizes:

```text
0,1,31,32,33,
1023,1024,1025,
32767,32768,32769
```

Test append/update/historical versions and production pop across every level transition.

## Performance

Compare against:

- List for mutable build/read workloads;
- static Vector only where semantically meaningful;
- O(n) source chunk iterator versus indexed `get(i)` differential benchmark implementation;
- host persistent vector only as labeled structural ceiling.
