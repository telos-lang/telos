# BinaryHeap implementation specification

## Representation

```text
_order: FrozenOrder<T>
_values: List<T>
```

Logical heap is a max-heap by default.

Index relations:

```text
parent(i) = (i - 1) ~/ 2
left(i)   = 2*i + 1
right(i)  = 2*i + 2
```

## Invariant

For every non-root index `i`:

```text
not (_values[i] > _values[parent(i)])
```

under retained FrozenOrder.

Equal values need no stability guarantee relative to insertion order.

## Why FrozenOrder matters

Heap layout also persists consequences of comparisons across calls. If `Ord` behavior changed live, a later pop could return the wrong priority. Therefore BinaryHeap validates that stable ordering evidence is a reusable language/runtime concept rather than a BTreeMap special case.

## Complexity

- peek O(1);
- push O(log n);
- pop O(log n);
- replaceTop O(log n);
- build-from-sequence can later use O(n) bottom-up heapify.

## Follow-up bulk constructor

After the basic type:

1. copy source into List;
2. start at last internal node;
3. siftDown each node to root;
4. retain one FrozenOrder for the heap.

This becomes a useful benchmark of comparison specialization and List indexed access.
