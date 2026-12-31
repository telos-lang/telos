# Deque, queue and stack

[Public selectors and examples](api.md) cover the six peers. The algorithms
live in [deque](../source/universe/collection/deque.telos),
[queue](../source/universe/collection/queue.telos) and
[stack](../source/universe/collection/stack.telos).

## Persistent endpoints

`Deque` stores a front Chain, a reverse back Chain and both counts.
At size two or greater each side is nonempty. A push prepends to one side.
A pop shares its tail. When an edit empties a side, split the remaining
spine near the midpoint and reverse the moved suffix. The constructor also
handles a singleton stored on either side. `reversed` swaps the two spines
and adjusts the front count without walking either spine.

A split of n elements costs O(n). Since the last evenly balanced state,
at least a constant fraction of n endpoint edits were necessary to reach
this imbalance. This amortization applies to a single line of descent.
Repeatedly popping from the same saved version can repeat the split.
Iteration walks the front and reverses the back once on demand. Total time
is O(n), temporary space O(back size). Indexed lookup costs O(n) worst case.

`Queue` restricts the deque to back insertion and front removal. It reuses
the deque cursor. `Stack` holds one Chain and a cached count. Its pop
shares the tail, and the Chain cursor needs no reversal.

## Writable endpoints

`MutDeque` stores the logical sequence as reverse(front List) followed by
back List. Both pushes append. If a pop would read the wrong end of a
nonempty List, split once into two Lists and publish them after construction.
A singleton pops directly. Size, first, last, strict `at` and optional `get`
take O(1). An iterator reads the owner directly with one position and
a version. It allocates no snapshot.

`MutQueue` owns one MutDeque. `MutStack` owns one List, appends to it and
pops its last slot. Neither exposes the backing collection. Freezing a
stack walks bottom to top. Collecting a stack preserves traversal order
by reversing a private buffer. No source is traversed twice.

## Verification

The [consumer](../probes/contracts/src/main.telos) checks old versions,
empty operations, singleton transitions, splits in both directions,
alternating pops, nested optional payloads and cursor invalidation.
For performance, separate steady-state throughput, one split, repeated
branching at a split, partial traversal and full traversal. Count copied
elements and allocated links separately from elapsed time.
