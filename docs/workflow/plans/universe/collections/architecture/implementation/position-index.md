# Incremental positional-index repair specification

## Target types

- `IndexedDict`
- `OrderedSet`

Both currently maintain:

```text
entries: Vec<Entry>
index: HashMap<Hash, Vec<slot>>
```

and rebuild the full index from a cloned entries Vec for multiple positional mutations.

## Goal

Keep the existing public semantics/native selector surface while making the representation mutation proportional to the actually shifted slots rather than cloning/rebuilding all storage.

## Reusable helper

`source/telos-core/heap/position_index.rs` specifies a shared `PositionIndex` helper.

Operations:

```text
prepareHashSlot(hash)      // current-runtime infallible/panic-on-host-OOM reserve
tryPrepareHashSlot(hash)   // future recoverable ResourceLimit policy
afterInsert(slot,hash)     // shift >= slot, append new position
afterRemove(slot,hash)     // delete exact position, shift > slot
afterMove(from,to)         // apply remove+insert positional permutation
replaceHash(slot,old,new)  // move one position between buckets
```

## Critical rule: no key callbacks during repair

Entry hashes were already computed at the public mutation boundary.

Index repair operates only on cached integer hashes and slot numbers.

Do not call user Hash/Eq again merely because positions moved.

## Insert commit protocol

Potential allocation points:

- entries Vec growth;
- HashMap bucket insertion;
- bucket Vec growth.

### Current runtime policy

Host/global allocator exhaustion is fatal rather than a catchable Telos error. Existing `IndexedDict`/`OrderedSet` Vec growth does not expose a recoverable allocation failure either.

The drop-in drafts therefore preserve that policy:

1. resolve key/equality and compute cached hash before mutation;
2. validate target position;
3. `prepare_hash_slot(hash)` before mutating entries so bucket growth is not deferred until after logical mutation begins;
4. insert into the entries Vec;
5. repair existing numeric positions and append the prepared slot, all without user callbacks.

A fatal host allocation catastrophe is outside ordinary rollback semantics.

### Future recoverable-resource policy

If Telos later makes these storage allocations recoverably fail with `ResourceLimit`, switch to `try_prepare_hash_slot` plus entry-Vec `try_reserve` and require all fallible reservations to complete before step 4.

Do not introduce that new error boundary as part of the representation-preserving optimization itself.

## Remove commit protocol

Removal requires no new index allocation.

1. validate index/lock;
2. read removed cached hash/value;
3. remove Vec entry;
4. remove its cached position;
5. decrement positions above removed slot.

All post-removal repair must be infallible.

## Move commit protocol

Move does not change hashes/membership.

After validating `from/to`:

1. remove entry from Vec;
2. insert at destination (existing capacity, no length growth);
3. remap all stored numeric positions using the exact permutation.

Do not rebuild any hash bucket.

## ReplaceAt (OrderedSet)

Replacing an entry with a key of a different cached hash may require a new bucket.

Protocol:

1. perform duplicate/equality lookup first;
2. prepare destination hash bucket;
3. replace Vec entry;
4. move the one slot from old hash bucket to new bucket.

If the new value is ordering/key-equal under existing Set semantics such that replacement is a no-op, skip repair.

## Complexity

The current Vec representation still makes positional operations O(n).

The change removes:

- O(n) Entry clone;
- full HashMap reallocation/rebuild;
- rehash of unchanged cached hashes;
- duplicate temporary memory proportional to n.

Slot-number repair remains O(n) in the worst case.

## Future representation trigger

Only consider stable EntryId + separate order storage when measurements show numeric slot repair dominates after this fix.

Possible trigger metrics:

- collections routinely >10k entries with frequent positional moves;
- repair >30–40% of mutation time;
- extra indirection has acceptable lookup cost.

## Tests

- insert at front/middle/back;
- remove front/middle/back;
- move both directions and identity move;
- hash collisions with several positions in one bucket;
- replacement changing hash;
- reentrant Hash/Eq during initial lookup but no callbacks during repair;
- lock/concurrent-mutation behavior;
- current fatal-allocation policy unchanged; if recoverable reserve policy is introduced later, failure before commit leaves both entries/index unchanged;
- lookup/indexOf after every mutation;
- random differential traces against current rebuild implementation.

## Source drafts

The plan now includes concrete rustfmt-valid integration drafts:

```text
source/telos-core/heap/position_index.rs
source/telos-core/heap/indexed_dict.rs
source/telos-core/heap/ordered_set.rs
source/tests/positional_collections_test.telos
```

`IndexedDictObject` and `OrderedSetObject` own `PositionIndex` directly. Their positional mutation methods perform in-place Vec edits plus `after_insert` / `after_move` / `after_remove` / `replace_hash`; the old `entries.clone()` + `build_index()` path is absent.

The Telos fixtures lock public position/membership/key/value behavior independently of the heap representation.
