# Concrete implementation type graph

This document freezes the intended internal type decomposition for the first implementation pass. Names are still implementation names, not language-level commitments.

## Public types

```text
BTreeMap<K |= Ord, V>       Value
MutBTreeMap<K |= Ord, V>    Object
BTreeSet<T |= Ord>          Value
MutBTreeSet<T |= Ord>       Object
```

## Internal semantic/runtime capabilities

```text
FrozenOrder<K |= Ord>       Value
FrozenStorage<T>            Value
BoundedStorage<T>           Object
```

`FrozenOrder<K>` is the stable comparison evidence retained by a tree.

`FrozenStorage<T>` is runtime-sized immutable contiguous storage.

`BoundedStorage<T>` is mutable fixed-capacity construction/edit storage whose initialized prefix is tracked independently from allocator capacity.

## Internal tree types

```text
BTreeNode<K |= Ord, V>          Value
BTreeNodeBuilder<K |= Ord, V>   Object
BTreeSearch                     data
BTreeInsert<K |= Ord, V>        data
BTreeDelete<K |= Ord, V>        data
BTreePathFrame<K |= Ord, V>     data
BTreeMapIter<K |= Ord, V>       Object
BTreeMapRangeIter<K |= Ord, V>  Object
```

### BTreeNode

Logical components:

```text
leaf: Bool
keys: FrozenStorage<K>
values: FrozenStorage<V>
children: FrozenStorage<BTreeNode<K,V>>
```

Derived invariants:

- `keys.size == values.size`.
- leaf => `children.size == 0`.
- internal => `children.size == keys.size + 1`.
- published `keys.size <= BTREE_MAX_KEYS`.
- every storage object reachable from a published node is immutable.

Size is not stored separately in the node; it is `keys.size`.

Subtree cardinality is intentionally not stored in v1.

### BTreeNodeBuilder

Transient mutable form used by both persistent path-copy updates and mutable tree operations.

Logical state:

```text
leaf: Bool
keys: BoundedStorage<K>
values: BoundedStorage<V>
children: BoundedStorage<BTreeNode<K,V>>
```

Builder capacities permit one transient overflow entry:

- stable max keys: 31;
- stable max children: 32;
- work max keys: 32;
- work max children: 33.

These values are initial tuning defaults, not public semantics.

### BTreeSearch

```telos
data BTreeSearch {
  Found(_ index: Int)
  Child(_ index: Int)
}
```

`Child(i)` means the key is absent from that node and an internal search must descend into child `i`; on a leaf it is the insertion position.

### BTreeInsert

```telos
data BTreeInsert<K |= Ord, V> {
  Unchanged(_ node: BTreeNode<K, V>)
  Updated(_ node: BTreeNode<K, V>, _ added: Bool)
  Split(
    _ left: BTreeNode<K, V>,
    _ key: K,
    _ value: V,
    _ right: BTreeNode<K, V>,
    _ added: Bool
  )
}
```

The split result is intentionally explicit rather than returning a nullable promotion. It gives the product optimizer a small closed product/variant shape to scalar-replace.

### BTreeDelete

```telos
data BTreeDelete<K |= Ord, V> {
  Missing(_ node: BTreeNode<K, V>)
  Removed(_ node: Option<BTreeNode<K, V>>, _ value: V)
}
```

`None` means a root became empty. Non-root callers are responsible for applying occupancy repair before/after descent according to the deletion algorithm spec.

### BTreePathFrame

Iterator frame:

```telos
data BTreePathFrame<K |= Ord, V>(
  node: BTreeNode<K, V>,
  index: Int
)
```

`index` is the next entry/child state required to resume in-order traversal. The frame is immutable; the iterator owns a mutable `List<BTreePathFrame<...>>` stack.

## BTreeMap fields

```text
_order: FrozenOrder<K>
_root: Option<BTreeNode<K,V>>
_size: Int
```

The order evidence is semantic state, not part of public extensional value identity unless the final specification says otherwise.

Every persistent child map produced by `setting`/`removing` reuses the exact same `_order` capability.

## MutBTreeMap fields

Preferred first representation:

```text
_order: FrozenOrder<K>
mut _root: Option<BTreeNode<K,V>>
mut _size: Int
mut _mutationVersion: Int
```

This first mutable implementation may still replace immutable nodes along the changed path. That is acceptable for C04 correctness but not the final performance target.

Second-stage representation may use mutable node objects with `BoundedStorage` in place, provided freeze creates or transfers immutable storage safely.

Keeping this two-stage path avoids requiring the hardest mutable-storage ownership machinery before the API is correct.

## Set reuse

`BTreeSet<T>` should initially delegate to the same internal tree kernel with Unit payload semantics.

Do not expose a public nested `BTreeMap<T,Unit>` value if that would leak map behavior/reflection. The source implementation may keep a private map field or share internal helper types.

## Lifetime graph

```text
BTreeMap
 ├─ FrozenOrder<K>  ───────────────┐
 └─ root: BTreeNode               │ shared by descendants
      ├─ FrozenStorage<K>          │
      ├─ FrozenStorage<V>          │
      └─ FrozenStorage<Node> ──────┘
```

Persistent update:

```text
old map ───────► unchanged subtrees
   │
   └─ update path copied into builders
          │
          └─ freeze
                │
new map ───────► new path + shared untouched subtrees
```

No `BoundedStorage` may be reachable from a published `BTreeMap`.

## Representation authority

The public map is allowed to change later to:

- inline-small representation;
- specialized leaf/internal nodes;
- packed storage for selected key types;
- alternative node degree;
- B+ representation;

without changing public behavior. Internal type names in this document are therefore implementation architecture, not reflection promises.
