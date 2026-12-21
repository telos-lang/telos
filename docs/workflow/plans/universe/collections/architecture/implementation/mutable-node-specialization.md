# In-place mutable B-tree specialization

## Purpose

This is the C05 physical representation target for `MutBTreeMap` after the correctness-first persistent-root wrapper is stable.

The mutable tree may use a different insertion algorithm from persistent BTreeMap as long as it preserves the same public key/order semantics and differential tests remain green.

## Representation

Use fully mutable nodes owned exclusively by one MutBTreeMap:

```text
MutBTreeMap
  _order: FrozenOrder<K>
  _root: Option<MutBTreeNode<K,V>>
  _size: Int
  _mutationVersion: Int

MutBTreeNode
  _leaf: Bool
  _keys: BoundedStorage<K>                    capacity 31
  _values: BoundedStorage<V>                  capacity 31
  _children: BoundedStorage<MutBTreeNode<K,V>> capacity 32
```

No mutable node/storage object may be shared between two mutable map identities.

## Why top-down insertion

The persistent source draft uses a 32-key transient overflow builder because immutable path-copy recursion naturally discovers overflow on return.

The mutable specialization should instead split a full child **before descending**:

```text
MAX_KEYS = 31
MIN_KEYS = 15
PIVOT    = 15

full child before split:
  31 keys

left:
  keys [0, 15)       = 15
promote:
  key[15]
right:
  keys (15, 31)      = 15
```

This lets mutable key stores have exact stable capacity 31 and avoids ever storing 32 keys in a live mutable node.

## Root insertion

```text
insert(key,value)
  if root absent:
    root = one-entry leaf
    size += 1
    version += 1
    return None

  if root.count == MAX_KEYS:
    oldRoot = root
    newRoot = internal empty
    newRoot.children.push(oldRoot)
    splitChild(newRoot, 0)
    root = newRoot

  return insertNonFull(root,key,value)
```

`splitChild` is callback-free. It moves existing values/references only.

## splitChild(parent,index)

Preconditions:

- parent is non-full;
- child[index] has exactly MAX_KEYS;
- child satisfies ordinary node invariants.

Steps:

1. capture pivot key/value at index 15;
2. allocate right node with same leaf flag;
3. move keys/values 16..31 into right;
4. if internal, move children 16..32 into right;
5. remove pivot and moved suffix from left, leaving 15 keys;
6. insert promoted key/value into parent at `index`;
7. insert right child into parent at `index+1`.

All allocations required for the right node must succeed before destructive movement starts.

## insertNonFull(node,key,value)

### Leaf

Binary-search node.

- Equal: replace mapped value only, preserving existing key representative.
- Child(i): insert key/value at i; node is known non-full.

### Internal

Binary-search node.

- Equal: replace mapped value only.
- Child(i):
  - if child i is full, split it;
  - compare query once against newly promoted separator;
  - Equal -> replace promoted value;
  - Greater -> increment child index;
  - Less -> keep index;
  - descend into selected non-full child.

Do not rerun a full node search after splitting.

## Top-down deletion

Reuse the same pre-descent occupancy rule already specified for persistent deletion:

> Never descend into a MIN_KEYS child. Borrow or merge first so the selected child has at least MIN_KEYS+1 keys, except a merge which produces MAX_KEYS.

Because nodes are mutable, borrow/merge rewrites parent/siblings in place after required allocations (normally none) are known safe.

### Borrow-left

```text
parent separator -> front(target)
left.max         -> parent separator
left.lastChild   -> front(target.children) if internal
```

### Borrow-right

```text
parent separator -> end(target)
right.min        -> parent separator
right.firstChild -> end(target.children) if internal
```

### Merge

Merge two minimal siblings + parent separator into the existing left node:

```text
15 + 1 + 15 = 31 keys
```

Then remove separator and right-child reference from parent.

## Mutation failure atomicity

In-place mutation weakens the trivial transactional property of the wrapper representation.

Rules:

1. perform all user comparisons needed to choose the structural action before destructive movement;
2. allocate any new right node/storage before changing parent/child storage;
3. perform bounded mechanical edits only after 1 and 2 succeed;
4. increment mutationVersion only after the public operation succeeds;
5. if a user callback can still run after mutation begins, the algorithm is wrong.

Split/borrow/merge themselves invoke no user behavior.

## Freeze

First optimized implementation may recursively copy mutable nodes into immutable BTreeNode storage.

```text
freezeNode(mutNode):
  freeze keys
  freeze values
  recursively freeze children
  construct immutable node
```

The mutable map remains usable after `freeze`; therefore copy-freeze is mandatory unless the API later gains a consuming freeze form.

## Consuming freeze candidate

A future operation such as:

```text
takeFrozen() -> BTreeMap<K,V>
```

could transfer ownership and invalidate/empty the mutable map, allowing storage sealing without copy.

This is a separate API/semantic decision and is not implied by ordinary `freeze`.

## Thaw

`BTreeMap.thaw` into fully mutable nodes recursively copies all nodes.

Possible later optimization: lazy copy-on-write thaw, but only with explicit per-node uniqueness/ownership evidence.

## Differential reference

Keep the persistent-root mutable implementation available in tests or behind an implementation feature until the in-place representation has extensive differential evidence.

For identical operation traces, compare:

- returned previous values;
- final ordered entries;
- size;
- bound/range answers;
- freeze result;
- mutation-version events;
- old frozen values;
- error/failure behavior.

## Performance acceptance

In-place nodes are accepted only if they materially reduce at least one of:

- allocations/update;
- bytes copied/update;
- update wall time;
- GC pressure;

without material regressions in lookup/iteration or unacceptable implementation complexity.
