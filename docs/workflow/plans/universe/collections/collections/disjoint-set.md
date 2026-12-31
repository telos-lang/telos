# DisjointSet and MutDisjointSet

[Source](../source/universe/collection/disjoint_set.telos) assigns each hash
key class one dense slot. The stored member is the first representative.
`size` counts members and `componentCount` counts roots. `contains` uses
the map's key relation. Missing operands yield None from `representative`,
`componentSize`, `connected` and `union`.

A successful `add` creates a singleton and returns true. A duplicate
returns false. `union` returns Some(true) for a merge and Some(false) if
the members already shared a root. A representative can change after any
successful union. Callers must not use it as a permanent component ID.

## Admission and updates

The index is a persistent Map. A single private List stores one cell per
member with the retained value, parent slot and root weight. The owner
rejects same-instance reentry during key callbacks. It stages a persistent
`setting` for the next slot. If cardinality did not grow, it discards that
candidate. Otherwise it computes the next component count, appends a
complete cell, and publishes the new index and count. A failed key callback
cannot leave a ghost member. No compensating key lookup runs on failure.

Union resolves both keys before touching either path. Iterative path halving
shortens searches. Attach the smaller root to the larger and update the
winning weight. Only roots have meaningful weights. The sum of root weights
equals size. The index is a bijection onto valid slots. The parent graph is
a forest whose roots point to themselves.

Freeze records a root and weight for every row and shares the immutable
index. Frozen queries read the root directly. Thaw rebuilds independent
cells without hashing. Storage is O(n). Parent operations cost amortized
O(alpha(n)) with union by size and path compression. Index work and user
callbacks are additional costs.

## Qualification

Compare operation traces against a component-label model. Check colliding
keys, duplicates, missing operands, old snapshots, throwing callbacks, nested
admission, failure before append and GC. Prove callback-free commit mechanics
under D032 and key lifetime under R006 before claiming publication safety.
