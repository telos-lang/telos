# Universe collections

[T0234](../../../tasks/open/universe.collection-modernization.md) tracks
delivery. [COLL007](../../../../implementation/COLL007-universe-collections/PROGRAM.md)
owns production checkpoints. This directory contains the collection design,
Telos implementation overlay, reference tests and measurement plan.

Start with the [API guide](collections/api.md) for constructors, operations,
examples and costs. Check [status](STATUS.md) before assuming a type ships
in the installed Universe. Existing language and library rules remain under
[docs/spec](../../../../spec/README.md).

To run the public examples from the repository root, use

```sh
docs/workflow/plans/universe/collections/scripts/check-collections.sh release
```

The script can [run a different client](IMPLEMENTER.md) or build a fresh
artifact in a temporary directory. The ordinary examples need no retained
comparison capability. Ordered families have a separate consumer.

## Source map

| Family | Contract | Implementation |
| --- | --- | --- |
| FIFO, LIFO and double-ended sequences | [Endpoint rules](collections/deque.md) | [Queue](source/universe/collection/queue.telos), [Stack](source/universe/collection/stack.telos), [Deque](source/universe/collection/deque.telos) |
| Fixed-capacity histories | [Ring buffer](collections/ring-buffer.md) | [RingBuffer](source/universe/collection/ring_buffer.telos) |
| Runtime-sized persistent sequences | [Vector](collections/persistent-vector.md) | [PersistentVector](source/universe/collection/persistent_vector.telos) |
| Grouped hash keys | [MultiMap](collections/multi-map.md) | [MultiMap](source/universe/collection/multi_map.telos) |
| Packed integer membership | [BitSet](collections/bitset.md) | [BitSet](source/universe/collection/bitset.telos) |
| Connectivity | [DisjointSet](collections/disjoint-set.md) | [Partition](source/universe/collection/disjoint_set.telos) |
| Maximum extraction and FIFO ties | [Binary heap](collections/binary-heap.md), [Priority queue](collections/priority-queue.md) | [Shared kernel](source/universe/collection/heap_core.telos), [BinaryHeap](source/universe/collection/binary_heap.telos), [PriorityQueue](source/universe/collection/priority_queue.telos) |
| Sorted keys | [Map](collections/btree-map.md), [Set](collections/btree-set.md) | [Both map peers](source/universe/collection/btree_map.telos), [Set peers](source/universe/collection/btree_set.telos) |
| Prefix lookup | [String keys](collections/radix-trie.md) | [Compressed radix tree](source/universe/collection/string_prefix_map.telos) |
| Iteration, sequence operations and map views | [Usage and costs](collections/utilities.md) | [Iter](source/universe/iteration/iter.telos), [algorithms](source/universe/collection/algorithms/), [map edits](source/universe-modernized/src/collection/mutable_map.telos) |
| Persistent text | [Rope](collections/rope.md) | [Rope and RopeBuilder](source/universe/text/rope.telos) |
| Existing families | [Audit](analysis/existing-collections-audit.md) | [Staged collection facade](source/universe-modernized/src/collection/.telos) |

## Execution

1. Read [resolved questions](QUESTIONS.md), [decisions](DECISIONS.md) and
   the [implementation sequence](IMPLEMENTER.md). The latter separates
   independent source changes from work requiring retained ordering.
2. Run [plan validation](scripts/validate-plan.sh) for syntax, documentation,
   source parity and links. A parser pass alone says nothing about execution.
3. Use [the public consumer](probes/contracts/src/main.telos) with
   [check-collections.sh](scripts/check-collections.sh). The script overlays
   selected modules onto a temporary copy of the live Universe. The historical
   [staged package](source/universe-modernized/README.md) is a review copy.
4. Follow [verification](verification/correctness.md) and
   [measurement](verification/performance.md) before promoting a family.
   Record a failure against its actual compiler, storage or library owner.

Telos owns topology, ordering policy, updates, iteration and bulk algorithms.
The runtime supplies general storage and evidence. Only optimize an ordinary
send after proving its binding or guarding it with a correct fallback.
[Language support](architecture/language-assistance.md),
[lowering](architecture/compiler-vm-assistance.md) and the
[implementation map](architecture/implementation/README.md) describe those
boundaries. [Roadmap](collections/roadmap.md) and
[expansion](collections/standard-library-expansion.md) distinguish the
selected families from specialized future work.
