# PersistentVector and MutPersistentVector

[Source](../source/universe/collection/persistent_vector.telos) implements
a runtime-sized sequence with shared historical versions. Use `Vector<T,N>`
when the extent belongs to the type. Use List for a contiguous mutable
sequence. None of their literal rules change.

## API

Both types support an empty constructor, `collect(source)`, `size`,
`isEmpty`, `first`, `last`, `get(index)`, `at(index)` and `iter`. First
and last return None when empty. Optional get normalizes a negative index
once and returns None on a miss. Direct at raises IndexError on every
negative or out-of-range index. The persistent subscript follows at.

| Operation | PersistentVector | MutPersistentVector |
| --- | --- | --- |
| Append | `appending(x)` returns the new vector | `append(x)` changes the owner |
| Replace | `setting(x, at: i)` accepts an end-relative offset | `set(x, at: i)` requires a canonical index |
| Remove the last item | `removingLast` returns a vector | `popLast` returns Option |
| Start editing | `thaw` creates a new owner | `clear` preserves the existing owner |
| Retain a version | Keep the current value | `freeze` returns the current persistent vector |

A failed replacement leaves the owner unchanged. The mutable cursor fails
after a successful edit until it has returned None. Empty pop, empty clear
and replacement by an identical value preserve it. The first None is final.
Snapshots preserve order and element references. A change to an element
object can still be visible through a saved version.

## Layout and cost

A vector owns a size, height, optional root and frozen tail. Each leaf
contains 32 elements. A branch has at most 32 children. Every child before
the rightmost child is full. The root has no redundant single-child level.
Nonempty vectors keep one to 32 elements in the tail.

Reads and replacements in the tail cost O(1) for fixed fanout. Elsewhere
a read descends one path. Replacement copies one node per level. An append
to a full tail promotes that leaf along the right spine and may grow the
root. A pop that exhausts the tail retrieves the last leaf and removes
redundant root levels. Worst-case update cost is O(log₃₂ n). A cursor visits
leaves in order, then the tail, with O(height) pending groups of children.

Both collectors fill one bounded chunk at a time. A full chunk becomes
the next frozen tail when another item arrives. The previous full tail
then enters the trie through the same path as individual append. Each
input slot is frozen once in its chunk. The builder never pre-scans a
cursor. A five-bit shift per level gives the initial child span.

Freeze and thaw cost O(1) because the writable peer holds a persistent root.
Subsequent writes still pay for copied paths. Reuse requires proof of
exclusive ownership. Trie shape never determines equality or hashing.

## Acceptance

[The public consumer](../probes/contracts/src/main.telos) checks the
empty builder and promotion at 1,057 elements. It replaces an element
after the root collapses and checks the old version.
[Structural fixtures](../source/tests/persistent_vector_test.telos) cover
boundary sizes, growth and collapse. For promotion also check type retention,
component privacy, object payload tracing and retained memory across version
chains. See the [implementation contract](../architecture/implementation/persistent-vector.md).
