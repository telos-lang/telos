# Iterator and range implementation specification

## In-order traversal state

Do not materialize an Array/List of map entries.

The persistent iterator owns a stack of immutable path frames. A frame records a node and the next in-order entry state.

For a multiway node with k keys, conceptual traversal is:

```text
child0, key0, child1, key1, ... child[k-1], key[k-1], child[k]
```

## Practical frame encoding

Use `(node, index)` where `index` identifies the next key in that node after its preceding child has been exhausted.

Initialization for full iteration:

1. start at root;
2. push frame `(node,0)`;
3. descend child0 until leaf;
4. leaf top yields key0.

After yielding key i:

- if leaf: advance frame index;
- if internal: descend child i+1, pushing its left spine;
- when a frame index reaches node.count, pop it;
- continue until stack empty.

An implementation may encode an explicit phase bit if this simpler invariant is difficult to express. Prefer correctness over clever integer phase encoding.

## Lower-bound initialization

To start at first key >= query:

At each node:

1. binary-search first index i whose key is >= query;
2. retain `(node,i)` as a possible resume frame;
3. if key i is Equal, initialize traversal exactly at that entry;
4. otherwise descend child i;
5. at leaf, begin at insertion position i.

The resulting stack contains enough ancestors to continue after the lower-bound leaf is exhausted.

## Upper-bound initialization

Same structure, searching first key > query.

## Range iterator

`BTreeMapRangeIter` wraps a normal positioned iterator plus an upper bound.

On every candidate entry:

- Included(high): stop when key > high;
- Excluded(high): stop when key >= high;
- Unbounded: never stop early.

Comparisons use the same FrozenOrder retained by the map.

Never call generic `Interval` comparison helpers if they would use live ordinary `<=>` instead of retained evidence.

## Mutable iterator

Preferred behavior matches MutMap:

fields:

```text
_source
_version
_stack
_done
```

`next`:

1. if done, return None without checking mutation;
2. assert source mutation version;
3. advance traversal;
4. if exhausted, set done and return None.

Any mutation event defined by the mutable-map contract invalidates an active iterator.

## Complexity

- creation full iterator: O(height);
- creation lower/range iterator: O(height * node-search);
- next: amortized O(1) node-edge traversal plus output materialization;
- memory: O(height).
