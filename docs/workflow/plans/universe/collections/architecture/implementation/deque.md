# Deque implementation specification

## v1 source representation

Use two Lists:

```text
logical sequence = reverse(front) + back
```

Operations:

- pushFront -> front.append;
- pushBack -> back.append;
- popFront -> front.popLast, rebalancing from back when empty;
- popBack -> back.popLast, rebalancing from front when empty.

## Rebalancing

When one side is empty, split the other side roughly in half and reconstruct both stacks in logical order.

This makes expensive O(n) rebuilds infrequent enough for amortized endpoint operations under the usual potential argument.

## Why not require the B-tree storage substrate

Deque is intentionally a control experiment.

If a pure List-based Telos implementation is competitive, no new ring-buffer VM object is needed.

If profiles show allocation/copy cost dominates, then a **generic circular buffer** substrate may be justified later. That decision should be based on Deque/List evidence, not assumed during BTreeMap work.

## Indexing

Logical index maps to:

```text
i < front.size
  -> front[front.size - 1 - i]
else
  -> back[i - front.size]
```

Negative indexes may normalize like existing sequence collections if the final API adopts Index.

## Iterator

Future iterator should capture mutation version and walk front backwards then back forwards without snapshot allocation.

The source draft omits the iterator until canonical ConcurrentMutation construction is available outside native collection primitives.
