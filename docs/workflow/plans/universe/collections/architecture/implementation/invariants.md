# Implementation invariants and debug assertions

## Node-local invariants

For every published node:

```text
0 <= count <= MAX_KEYS
keys.size == values.size == count
leaf -> children.size == 0
!leaf -> children.size == count + 1
```

For non-root nodes:

```text
MIN_KEYS <= count <= MAX_KEYS
```

Root:

- empty map has no root;
- non-empty leaf root has `1..MAX_KEYS` keys;
- non-leaf root has `1..MAX_KEYS` keys after normalization.

A zero-key internal root exists only transiently during deletion before root collapse.

## Ordering invariants

For each node:

```text
key[i] < key[i+1]
```

under the exact FrozenOrder retained by the owning map.

For internal node separator key `key[i]`:

```text
all keys(child[i]) < key[i]
all keys(child[i+1]) > key[i]
```

Equal keys never occupy separate entries.

## Height invariant

All leaves occur at one depth.

## Cardinality

Recursive entry count equals map `_size`.

## Representative invariant

When incoming key compares Equal to stored key:

- stored key slot is unchanged;
- mapped value may change;
- size does not change.

Delete + later reinsert may establish a new representative.

## Persistence invariant

No operation on map M may mutate any node/storage reachable from M.

After `M2 = M.setting(...)` or `M.removing(...)`:

- M behavior is unchanged;
- M2 may share untouched subtrees with M;
- every changed node/storage belongs to newly published immutable state.

## Builder invariants

Builders may temporarily hold:

```text
keys <= WORK_KEYS = 32
children <= WORK_CHILDREN = 33
```

Only `split` may freeze a 32-key builder, and it freezes it as two legal nodes rather than publishing the overflow node.

## Deletion descent invariant

Except root, recursive deletion is entered on a node with at least `MIN_KEYS + 1` keys whenever deleting an absent-or-lower key could reduce occupancy.

`prepareDeleteChild` is the only helper allowed to establish this by sibling borrow/merge before descent.

## Iterator invariants

Persistent iterator stack:

- each frame refers to immutable node;
- frame index is in `0..=node.count`;
- frames describe one root-to-current traversal frontier;
- yielded keys are strictly increasing.

Mutable iterator additionally retains the source mutation version.

## Debug validator design

Implement a test-only validator returning a summary:

```text
NodeSummary
  minKey
  maxKey
  height
  entries
```

Recursive validation:

1. assert local cardinalities;
2. assert local key ordering;
3. validate children;
4. assert adjacent child max/min against separators;
5. assert child heights equal;
6. sum entries.

Root validator compares total entries to map.size.

## Assertions versus recoverable errors

Structural invariant failures are implementation defects, not user argument errors.

Use internal assertion/runtime-internal failure paths in debug/testing. Public operations should not return `Result` for impossible tree corruption.
