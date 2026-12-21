# PriorityQueue<T, P |= Ord> — proposed contract

Status: design only. Depends on R001/C01 and a comparison-safe heap kernel.
See [BinaryHeap source](../source/universe/collection/binary_heap.telos).

A mutable max-priority queue separates payload T from ordering key P; T has no
Ord or Eq requirement. Higher priority is returned first, equal priorities FIFO.
This is intentionally a distinct semantic contract from BinaryHeap's unspecified
equal-element order. A min-priority variant can use reversed retained order,
not a separate native algorithm.

Proposed public shape: empty constructor, size, isEmpty, enqueue(value, priority:),
peek and pop returning Option of a labeled payload/priority product, clear.
No implicit priority updates, arbitrary removal, handles, or iterator in the
first release. To change priority, remove/reinsert through a future explicit
handle API rather than mutating an admitted priority in place.

## Internal order

Retain FrozenOrder<P> once. Each entry contains value, priority and a monotonic
Int serial assigned only on successful insertion. Compare priority using that
exact retained order; on Equal compare serial in reverse numerical order so
earlier serial ranks higher in a max heap. Unordered violates the admitted Ord
law; fail before mutation. Payload is never compared. Telos Int is semantically
unbounded; physical immediate-to-large-Int promotion is a resource boundary,
not permission to wrap serial. Clear may reset serial only when no live entry
or externally observable token survives.

Do not merely declare PriorityItem |= Ord and call latest-world P#<=> inside
its comparison body. Capturing the outer item comparator alone does not
demonstrate that nested priority sends use the original retained witness.
Reuse a private source heap kernel parameterized by explicit retained
comparison evidence; ordinary BinaryHeap<T> supplies FrozenOrder<T>, the
queue supplies the retained priority/serial comparator. No arbitrary public
comparator API is implied by this proposal.

## Heap transaction requirement

The present BinaryHeap source appends/replaces/pops before invoking sift
comparisons. A throwing callback can leave malformed topology. This is a
shared blocker, not something to duplicate in PriorityQueue.

Plan a path before mutation: compute the upward insertion path or downward
replacement path against the original heap and candidate item; store visited
indices or destination. For pop, plan against the logical length n-1, excluding
the old final slot. For replaceTop/pushPop, preflight their root comparison
and path in source order. Under a same-instance reentrancy guard, reserve
any needed capacity and stage serial increment, then apply the path through
callback-free, no-fail indexed moves; publish length and serial once. Failure
leaves the original sequence and next serial intact. Bulk heapify may build a
private candidate and discard it on failure. D032 guards apply to internal
ordinary sends; do not change comparison order/count as an incidental optimization.

## Verification

Model with a simple sorted List of (priority, serial, payload). Check FIFO
for equal priorities, mixed priorities, payload with no Ord, duplicate payloads,
empty pop, clear, failed enqueue, exact comparison trace, throwing comparator
at each sift step, reentrancy, retained-world publication and GC. Include
large serial values. Complexity target O(log n) enqueue/pop, O(1) peek,
O(n) storage, excluding callback cost. P19 and P01 measure source heap
policy and retained comparison separately.
