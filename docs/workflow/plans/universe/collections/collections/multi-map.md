# MultiMap and MutMultiMap

[Source](../source/universe/collection/multi_map.telos) stores a
`Map<K, PersistentVector<V>>` and total pair count. The hash map owns key
equivalence and representative choice. Each group is nonempty. Equal values
may appear more than once. `size` counts pairs and `keyCount` counts groups.

`get(key)` returns an optional immutable group. `values(for: key)` returns an
empty vector on a miss. Neither admits a key. `groups` returns the immutable
map of vectors. Pair traversal visits groups in key insertion order and
members in group insertion order. Collecting interleaved pairs groups them
while preserving the order within each group.

`adding(value, for: key)` appends an occurrence. `removing(value, for: key)`
removes the first occurrence under ordinary value equality. It stops
comparing at that occurrence and shifts only its suffix. The last removal
drops the key. `removingAll(for: key)` drops one whole group. A missing
removal preserves the receiver. Readmission puts the key at the end.

The mutable selectors are `add`, `remove`, `removeAll` and `clear`. A single
removal returns Bool, a group removal returns the number removed. Nested
edits during a key or value callback raise. The old root remains published
until the new one is ready. Iterators and returned groups keep their initial
version even when the mutable owner changes.

Freeze and thaw share the root in constant time. Append copies a map path
and a bounded vector spine. Single removal scans the group up to the first
match and copies a vector path per shifted element. A whole-group removal
requires no payload scan. Pair iteration visits each group and member once.
Any optimization that fuses key callbacks requires R006.
