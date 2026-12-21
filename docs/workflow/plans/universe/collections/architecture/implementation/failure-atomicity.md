# Failure atomicity and callback discipline

## Persistent map

Persistent operations are naturally transactional because old nodes are immutable.

Required rule:

> No new root becomes observable until every callback/comparison and allocation needed for that returned value has completed.

## Comparison callbacks

Every search comparison uses FrozenOrder.

Do not move values between buffers by invoking user code.

Split/merge/borrow are callback-free once structural indices are known.

## Value replacement

`setting(value, for:key)` performs key comparisons first. If key is found, it may evaluate `===` between previous/new mapped values for semantic no-op detection.

No existing node is mutated before that check.

## Resource failure

Any ResourceLimit/allocation failure during persistent update leaves receiver valid and unchanged.

Transient builders may be abandoned.

## Mutable correctness-first wrapper

The C04 wrapper computes a complete new persistent value first, then assigns `_value` and increments mutation version.

If persistent update throws, mutable receiver remains unchanged.

This is a strong reason to land the wrapper before in-place mutable nodes.

## Future in-place mutation

Once MutBTreeMap edits nodes in place, failure atomicity becomes harder.

Two acceptable strategies:

1. preallocate all nodes/storage needed for a split/rebalance before first observable mutation;
2. use local rollback guards for bounded mechanical edits.

Do not partially rotate/merge and then execute a user comparison that can throw.

Top-down mutable algorithms should therefore separate:

```text
comparison / route choice
allocation
mechanical mutation
```

in that order whenever possible.

## Iterators

Mutation version increments only after successful observable mutation.

A failed operation that leaves collection unchanged must not invalidate active iterators.

## Freeze

Copy-freeze cannot fail after publication of the new persistent map. Allocate/copy all immutable storage first, then construct/publish root.

## Bulk construction

Builder failure may consume source iterator elements but must not leak partially built persistent collection.

Sorted-input validation should compare before publishing final root.
