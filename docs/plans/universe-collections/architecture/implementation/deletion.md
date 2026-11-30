# Persistent deletion implementation specification

Deletion is the highest-risk tree algorithm. This document gives the exact source algorithm implementers should follow.

Definitions for v1:

- `MIN = 15` keys for every non-root node.
- a child is **minimal** when it has exactly MIN keys.
- before descending into a minimal child, transform the parent/adjacent children so the chosen descendant has at least MIN+1 keys, except when merging necessarily yields `2*MIN+1`.

## Top-level removal

```text
remove(root,key)
  if root absent -> missing
  result = deleteFromNode(root,key,isRoot=true)
  if missing -> return original map
  if returned root has 0 keys:
      leaf -> empty map
      internal -> only child becomes root
  size -= 1
```

Old root and all old subtrees remain immutable.

## Case A — key is in a leaf

1. Copy the leaf into a builder.
2. Remove key and mapped value at index.
3. Freeze and return Removed(newLeaf, oldValue).

No child storage changes.

## Case B — key is in an internal node

Let key index be `i`, left child `L = child[i]`, right child `R = child[i+1]`.

### B1 — left child has > MIN keys

1. Find predecessor entry = maximum entry in L.
2. Recursively delete predecessor from L.
3. Copy parent.
4. Replace parent key/value at i with predecessor.
5. Replace child i with updated L.
6. Return removed original mapped value.

### B2 — right child has > MIN keys

Symmetric using successor = minimum entry in R.

### B3 — both children minimal

Merge:

```text
merged = L
       + parent entry[i]
       + R
```

The merged node has `MIN + 1 + MIN = 31` keys, exactly stable max.

Then:

1. parent builder removes entry i;
2. parent builder replaces child i with merged;
3. parent builder removes old child i+1;
4. recursively delete target key from merged;
5. replace child i with recursive result;
6. freeze parent.

If parent is root and becomes empty, root-collapse happens at top level.

## Case C — key is absent from current internal node

Search returns child index i.

If child i has > MIN keys, recurse directly and replace that child in a copied parent.

If child i is minimal, repair before descent.

### C1 — borrow from left sibling

Applicable when i > 0 and left sibling has > MIN keys.

Rotation:

```text
parent separator i-1  -> front of child
left sibling max      -> parent separator i-1
left sibling last child (if internal) -> front child of target
```

Persistent operation creates new left sibling, new target child, and new parent; other children are shared.

Then descend into the repaired target.

### C2 — borrow from right sibling

Applicable when i+1 < childCount and right sibling has > MIN keys.

Rotation:

```text
parent separator i    -> end of child
right sibling min     -> parent separator i
right sibling first child (if internal) -> end child of target
```

Then descend.

### C3 — merge with sibling

If neither sibling can lend:

- prefer right merge when right sibling exists;
- otherwise merge left and decrement the descent index.

Merge uses one parent separator and produces exactly 31 keys when both children are minimal.

Then recurse into the merged child.

## Callback/comparison discipline

All key comparisons needed to choose the structural case occur through the map's FrozenOrder.

Once a node index/case is known, moving/copying keys and values does not call user comparison/equality behavior.

Do not recompute ordering while copying entries.

## Failure atomicity

Persistent deletion can allocate several sibling/parent builders before recursive completion.

On error:

- no old node is mutated;
- partially built transient stores become unreachable;
- original map remains valid.

## Helper decomposition

Recommended source helpers:

```text
deleteNode(order,node,key,isRoot) -> BTreeDelete
deleteInternalHit(order,node,index,key) -> BTreeDelete
prepareDeleteChild(node,index) -> DeletePreparation
borrowLeft(parent,index) -> PreparedParent
borrowRight(parent,index) -> PreparedParent
mergeChildren(parent,index) -> PreparedParent
minimumEntry(node)
maximumEntry(node)
```

`prepareDeleteChild` should return the rebuilt parent plus the actual descent index; it should not hide recursion.

## Verification

Each structural helper needs a deterministic fixture that forces its case. Random property tests are additional evidence, not a replacement.
