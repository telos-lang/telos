# BinaryHeap and MutBinaryHeap

[MutBinaryHeap](../source/universe/collection/binary_heap.telos) owns a
[shared heap](../source/universe/collection/heap_core.telos) and one
retained total order. `BinaryHeap` stores an immutable snapshot of the
slots with the same order. Equal elements have no FIFO guarantee. Use
[PriorityQueue](priority-queue.md) for stable ties or unordered payloads.

Both constructors accept an empty call, `from(source)` or `collect(source)`.
Bottom-up heapification is linear. Both expose `size`, `isEmpty` and O(1)
`peek`. The mutable peer supports `push`, `pop`, `replaceTop`, `pushPop`,
`clear`, `freeze` and `drainSorted`. On an empty heap, pop returns None,
replacement inserts the candidate and returns None, and push-pop
returns its input without changing the heap.

`pushPop` retains the resident on a tie. It needs at most one descent.
The kernel records directions as bits in an Int, then moves one child per
level without comparing again. Insert determines the destination before
appending. A comparison failure leaves the old slots intact. A nested
mutation raises and the guard clears on all exits.

`sorted` returns a descending List from an independent thawed copy.
`drainSorted` consumes the writable heap. Both cost O(n log n). A snapshot
or thaw copies O(n) slots without reheapification. Ordinary iteration is
absent because array order and extraction order differ in meaning and cost.
Public promotion requires R001.
