# Correctness verification

## Strategy

Use three layers:

1. **deterministic invariant tests** for exact corner cases;
2. **model-based/property tests** across generated operation sequences;
3. **cross-layer runtime tests** for storage, GC, DispatchWorld, artifacts, and compiler optimization equivalence.

Do not substitute a large random test for precise invariant cases.

## Structural invariant checker

Test builds should be able to validate a tree recursively:

- node occupancy within root/non-root bounds;
- node keys strictly ordered under retained evidence;
- internal child count = key count + 1;
- child key ranges respect separators;
- all leaves at one depth;
- recursively counted entries = map size;
- no mutable storage is reachable from persistent published nodes;
- optional: detect accidental cycles.

This checker is a test/debug aid, not a public API.

Run after every operation in exhaustive small-state and property tests.

## Deterministic insertion matrix

For small capacities/test degree where practical:

- empty insert;
- duplicate Equal insert;
- ascending sequence;
- descending sequence;
- alternating low/high;
- root split;
- left child split;
- middle child split;
- right child split;
- repeated multi-level splits.

Verify first key representative survives Equal replacement.

## Deterministic deletion matrix

Exercise every textbook case:

- delete from leaf without rebalance;
- borrow from left sibling;
- borrow from right sibling;
- merge left;
- merge right;
- delete separator using predecessor;
- delete separator using successor;
- merge around separator;
- root collapse;
- delete final entry;
- absent delete no-op.

Persistent tests also retain every prior version and verify it after later updates.

## Lookup/bound matrix

For every small map:

- each present key;
- keys below minimum;
- above maximum;
- gaps between stored keys;
- Equal-but-not-identical representatives;
- lowerBound exact hit;
- lowerBound gap;
- upperBound exact hit;
- upperBound gap.

## Iteration

Assert:

- exactly `size` entries;
- strictly increasing keys;
- stored representatives returned;
- values match model;
- persistent iteration remains valid after deriving newer maps;
- mutable iteration detects specified mutations;
- semantic no-op mutations follow ratified version rules;
- exhausted mutable iterators obey chosen contract.

## Persistence

For an operation chain:

```text
m0 -> m1 -> m2 -> ... -> mn
```

retain all maps and compare each against its historical model after every later operation.

This catches accidental shared mutation immediately.

## Model-based operation sequences

Operation generator:

- set/insert;
- remove;
- get;
- contains;
- lower/upper bound;
- iterate;
- range iterate;
- freeze/thaw for mutable peer.

Model can be a sorted List of entries using a deliberately simple comparison algorithm.

For Telos property tests, extend `packages/hypothesis` collection strategies or add operation-sequence strategies there if that is the owning abstraction.

## Ordering evidence tests

These are mandatory, not “advanced” tests:

- behavior publication between operations;
- old/new map world behavior;
- reflected candidate changes;
- persistent derivation;
- artifact round trip.

See C01.

## GC/storage tests

For any new storage kind:

- keys/values containing heap objects;
- force GC between insert/search/remove;
- remove values and verify no invalid references;
- freeze and collect mutable builder when legal;
- multiple persistent maps sharing subtrees;
- nested BTreeMap values/keys if lawful.

## Compiler equivalence

For every optimization added in C05:

- optimized versus disabled/reference mode;
- same result;
- same errors;
- same side-effect/comparison call counts where semantics require;
- same world behavior.

A faster path that invokes `<=>` a different observable number/order of times may be a semantic change if comparisons can have effects under current language rules. Resolve purity/effect assumptions explicitly before reordering or caching comparisons.

## Exhaustive small-state testing

For a reduced test degree or naturally small map:

- enumerate permutations of small unique key sets;
- enumerate deletes from every resulting map;
- compare structure/model after each step.

This is especially valuable for deletion, where random tests may miss rare borrow/merge sequences.

## Negative tests

- missing `Ord` evidence;
- illegal range construction if applicable;
- concurrent mutation error;
- storage bounds/resource failures;
- unsupported ordering evidence acquisition if C01 defines such a case.

Diagnostics should be asserted structurally where the test framework supports it.
