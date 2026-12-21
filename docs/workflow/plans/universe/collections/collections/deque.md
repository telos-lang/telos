# Deque plan

## Why it belongs in this program

Deque is the cleanest second consumer of a reusable storage substrate. It has no tree balancing and no key evidence, so it can reveal whether storage APIs themselves are efficient.

## Target

Start with mutable `Deque<T>` as an `Object`.

Desired operations:

- `size`
- `isEmpty`
- `pushFront`, `pushBack`
- `popFront`, `popBack`
- `first`, `last`
- iteration
- optional indexed access if complexity can remain O(1)

## Representation experiments

1. circular growable contiguous buffer;
2. fixed-size chunk ring.

The first should be preferred unless growth/copy profiles justify chunking.

## Reused assistance

- contiguous storage allocation;
- generic range copy;
- bounds-check optimization;
- mutation versioning for iterators.

No Deque-specific VM primitive should be necessary.
