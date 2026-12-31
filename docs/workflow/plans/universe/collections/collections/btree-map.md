# BTreeMap and MutBTreeMap

[Both peers](../source/universe/collection/btree_map.telos) retain a single
ordering capability for K. The first key admitted in each comparison class
remains its stored representative. The latest value wins. Removing the class
ends that admission. A later insertion chooses a new representative.

## Lookups

Both peers have `size`, `isEmpty`, `get(key)`, `containsKey(key)` and
indexing. get returns an Option. A missing subscript raises KeyError.
Lookup requires K so the retained order covers both operands. An unordered
result violates the contract and must never be treated as a miss.

| Query | Optional entry returned |
| --- | --- |
| `firstEntry` | Least key |
| `lastEntry` | Greatest key |
| `lowerBound(key)` | Least key greater than or equal to key |
| `upperBound(key)` | Least key strictly greater than key |

`iter` produces labeled `(key: K, value: V)` pairs in increasing key order.
`entries(in: interval)` seeks once and follows the same traversal through the
last admitted endpoint. Interpret inclusion, exclusion, unbounded endpoints
and empty intervals using the map's retained order. Cursor space is O(height).
Visiting k entries from a bound takes O(log n + k) at fixed degree.

## Edits

| Persistent | Writable | Behavior |
| --- | --- | --- |
| `setting(value, for: key)` | `insert(value, for: key)` | New map or optional previous value |
| `removing(key)` | `remove(key)` | New map or optional removed value |
| `settingAll(source)` | `setAll(source)` | Apply pairs in encounter order |
| `removingAll(keys)` | `removeAll(keys)` | Remove the named classes in order |
| `thaw` | `freeze` | Share a persistent root, retain the same order |

Both peers accept `collect(source)`. The writable peer supports subscript
assignment, `clear` and `clone`. Batch mutations publish one successful edit
at a time. An error leaves preceding successful edits visible. A single
update builds its candidate before publication and checks for intervening
edits. Missing removal, identical replacement and empty clear preserve
active cursors. A successful change invalidates an active cursor, including
a range cursor. Observed exhaustion is permanent.

Lookup and path-copy edits take O(log n) at fixed degree. Freeze, thaw and
clone take O(1). Later edits copy the affected paths. [Set](btree-set.md)
uses the same tree. The tree supplies neither a public mapping Hash nor
cross-world equality. Compare iteration results in the differential model.

## Qualification

Use the [ordered consumer](../probes/ordered/src/main.telos),
[model](../source/tests/btree_model.telos) and
[structural tests](../source/tests/btree_structure_test.telos). Promotion
requires [retained ordering](../architecture/ordering-worlds.md) and
[storage](../architecture/storage-contract.md), including fresh artifact
readmission, GC, callback failure, later behavior publication, lower and
upper endpoints and root collapse.
