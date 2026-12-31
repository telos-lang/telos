# BTreeSet and MutBTreeSet

[Both peers](../source/universe/collection/btree_set.telos) store Unit
values in the [ordered map](btree-map.md). The same search, balancing,
bounds, range traversal and comparison capability serve both families.
Two members belong to one class when the retained comparison returns Equal.
The first admitted representative survives until removal.

Both peers provide an empty constructor, `collect`, `size`, `isEmpty`,
`contains(x)`, `get(x)`, `first`, `last`, `lowerBound(x)`, `upperBound(x)`,
`iter` and `values(in: interval)`. get returns the stored representative
in an Option. Iteration follows increasing order.

| Persistent | Writable | Effect |
| --- | --- | --- |
| `adding(x)` | `insert(x)` | Admit the member if its class is absent |
| `removing(x)` | `remove(x)` | Remove the matching class |
| `addingAll(source)` | `addAll(source)` | Admit members in source order |
| `removingAll(source)` | `removeAll(source)` | Remove the given classes |
| `thaw` | `freeze` | Share the root and retain its ordering capability |

Single writable edits report whether membership changed. Clone creates an
independent owner. Clear preserves the order capability. Duplicate insert,
missing removal and empty clear leave active cursors valid.

## Algebra

The persistent receiver supplies the order and representatives for
`union`, `difference`, `intersection` and `symmetricDifference`. Union admits
new classes in the right operand's traversal order. Intersection probes the
receiver to retain its representatives. Symmetric difference first groups
the right operand under the receiver's relation so a class is toggled once.
Predicates are `isSubset(of:)`, `isSuperset(of:)` and `isDisjoint(with:)`.

Test distinct representatives that compare equal and operands from different
worlds. Compare bounds and contents against a sorted unique List under the
receiver's retained order. Measure Unit payload overhead before considering
a specialized node layout.
