# PriorityQueue and MutPriorityQueue

[Source](../source/universe/collection/priority_queue.telos) stores a payload
T and priority P. Only P needs `Ord`. The greatest priority wins. When
priorities compare equal, the smaller admission serial wins. The payload
never participates in a comparison. This makes equal-priority scheduling
FIFO, including across a snapshot followed by more admissions.

Both peers expose `size`, `isEmpty` and `peek`. The mutable API supplies
`enqueue(value, priority: p)`, `dequeue`, `clear` and `freeze`. Both peek and
dequeue return `Option<(value: T, priority: P)>`. The frozen queue supplies
`thaw`. There are no heap-slot handles. Mutating an admitted key in a way
that changes its order violates the key contract.

Capture `FrozenOrder<P>` once. The comparator passed to the
[shared heap](binary-heap.md) closes over this capability. It compares the
two priorities first and examines serials only on Equal. Unordered raises
before any heap edit. A successful enqueue publishes its precomputed next
serial after the push. Emptying by clear may restart at zero. Int serials
must never wrap. A failed edit preserves the next serial.

Enqueue and dequeue cost O(log n) comparisons. Peek costs O(1). Snapshots
copy O(n) entries and retain their order and next serial. Test against a
list sorted by descending priority and ascending admission. Include opaque
payloads, ties across thaw, throwing comparisons at each sift depth, reentry,
world publication and GC. R001 blocks public promotion of both heap families.
