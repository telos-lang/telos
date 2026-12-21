# MutableBag iterator/version alignment proposal (R005)

## Semantic status

The authoritative `MutableBag` specification currently requires live occurrence iteration. The base `Iter` protocol does not define mutation-during-iteration behavior and explicitly allows collection specifications to impose their own rule.

Therefore this document is an **R005 semantic migration proposal**, not authority to patch production implementation directly.

`Buffer` explicitly retains live current-prefix iteration. `List` currently leaves mutation behavior unspecified. Neither should be changed by analogy with this proposal.

## Finding

`MutableBag<T>` currently protects structural mutation during reentrant Hash/Eq sends using `reentrant_depth`, but unlike `MutMap` and `MutSet` it has no monotonic mutation version.

Its source iterators read live positional slots:

```text
MutableBagIter:
  rawAt(index)
  rawCountAt(index)

MutableBagEntriesIter:
  view.at(index)
```

Removing a distinct member shifts later slots. Changing an existing member's multiplicity changes the repeated-element iteration sequence. Mutation between `next` calls can therefore skip/repeat/change observations without detection.

## Proposed semantic contract

If R005 chooses fail-fast semantics, align with the mature mutable keyed collections:

> An active MutableBag iterator is fail-fast when any successful mutation changes the observable multiset/entry sequence. Once exhaustion has been observed, later mutation is irrelevant and subsequent `next` remains `None`.

## Which operations advance the version

### Advance

- adding a new distinct member;
- increasing an existing positive count;
- decreasing an existing count;
- removing a distinct member;
- non-empty clear.

Reason: every one changes the logical repeated-element sequence or entry `(value,count)` sequence.

### Do not advance

- add with count 0;
- remove with count 0;
- remove absent value;
- clear already empty;
- any operation rejected before mutation.

## Concrete replacement drafts

The planning workspace now includes parser/rustfmt-valid drop-in replacements:

```text
source/universe/collection/mutable_bag.telos
source/telos-core/heap/mutable_bag.rs
source/telos-core/primitive/mutable_bag.rs
source/tests/mutable_bag_version_test.telos
```

They implement the version law below while preserving the existing reentrant Hash/Eq lock and storage representation.

## Heap representation

Extend `MutableBagObject`:

```rust
version: u64
```

with:

```text
version()
bump_version()
```

Commit points:

- `insert_new`: bump after entry/index/total successfully updated;
- `set_count`: bump when count actually differs;
- `remove_at`: bump after entry/index/total repair;
- `clear`: bump only if nonempty.

## Primitive surface

Add internal bridges matching MutMap/MutSet:

```telos
internal native mutationVersion -> Int
internal native rawAssertVersion(_ expected:Int) -> Unit
```

These are not new public collection operations; they establish the common mutable-iterator contract.

`rawAssertVersion` raises canonical `ConcurrentMutation { collection: "MutableBag" }`.

## Source iterator

```telos
class MutableBagIter<T> {
  _source
  _version
  _index
  _remaining
  _current
  _done

  next:
    if done -> None
    source.rawAssertVersion(version)
    ...
    when exhausted set done=true
}
```

The guard occurs **before** reading the next slot/count.

### Count mutation while yielding one member

Suppose current member has count 100 and 10 occurrences have been yielded.

If its count changes before next call, version mismatch raises rather than continuing with stale `_remaining`.

## Entries view iterator

`MutableBagEntriesView` may remain a lightweight live view, but its iterator captures the source version and fails fast.

Direct `entries.at(index)` remains a live point observation unless the public spec chooses otherwise.

## Equality and other multi-step observations

`MutableBag.==` currently snapshots entries into two source Lists using live `rawAt/rawCountAt` reads and performs user equality afterward.

Potential concurrent/self-reentrant mutation semantics should be audited separately.

At minimum, version guards can make the initial snapshots internally consistent:

```text
capture version
copy raw entries
assert same version
```

Do not broaden this task into redesigning equality unless tests expose an existing inconsistency.

## Position index

`MutableBagObject::remove_at` already repairs shifted cached-hash slots incrementally without re-running key callbacks.

It should **not** mechanically switch to the generic PositionIndex helper if that helper scans more state than the existing targeted repair.

Share helper algorithms/types only when they preserve or improve complexity.

## Failure atomicity

Version advances only after successful mutation.

Failed numeric-limit checks, reentrant mutation rejection, or allocation failure must not invalidate iterators when the bag remains unchanged.

Audit `insert_new` capacity allocation exactly as for IndexedDict/OrderedSet: if HashMap/bucket growth can fail recoverably after entry Vec mutation begins, pre-reserve before commit.

## Tests

- iterator after count increase -> ConcurrentMutation;
- iterator after partial count decrease -> ConcurrentMutation;
- iterator after distinct insertion/removal -> ConcurrentMutation;
- entries iterator same cases;
- zero-count add/remove does not invalidate;
- absent removal does not invalidate;
- empty clear does not invalidate;
- exhausted iterator remains None after later mutation;
- reentrant Hash/Eq mutation behavior unchanged;
- mutation failure leaves version unchanged.

## Performance

Version guard adds one O(1) internal primitive/read per `next`, matching MutMap/MutSet precedent.

P13 should confirm the cost is negligible and can be devirtualized/inlined by general iterator specialization.

## Naming

Do not rename `MutableBag` merely to match `MutMap`/`MutSet` as part of this correction. Naming cleanup is an independent compatibility decision.
