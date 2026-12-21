# Bulk construction specification

## Two separate goals

Bulk construction has two implementation stages and they should not be conflated:

1. **C04 arbitrary Collect** — build through MutBTreeMap, then freeze.
2. **C05 sorted-input builder** — exploit monotonic keys and a cached right spine to eliminate repeated tree search.

## Arbitrary input

Long-term `BTreeMap.collect` should use:

```text
builder = MutBTreeMap<K,V>()
for entry in source:
  builder.insert(entry.value, for: entry.key)
return builder.freeze
```

Once the in-place mutable representation lands, this removes persistent path copying from bulk construction.

With the correctness-first mutable wrapper it remains semantically correct but not yet allocation-optimal.

## Sorted input contract

Internal form:

```text
buildSorted<I>(source: I) -> Result<BTreeMap<K,V>, SortedInputError>
```

where source item is `(key,value)` and the result retains one FrozenOrder<K> captured before source consumption.

Potential public API is deferred.

## Validation

For each adjacent input entry under retained FrozenOrder:

- Less: accept new key class;
- Equal: preserve the first key representative and replace its mapped value with the latest value;
- Greater: return SortedInputError;
- Unordered: Ord invariant violation.

Do not trust a caller's sorted claim unless the type system carries stronger proof.

## C05 preferred algorithm — mutable right-spine builder

The builder is specialized for monotonic input and is not the public mutable map.

### Builder-level representation

For each active height level retain:

```text
SortedLevel<K,V>
  keys: BoundedStorage<K>                     work capacity 32
  values: BoundedStorage<V>                   work capacity 32
  finalizedChildren: BoundedStorage<Node>     work capacity 32
  currentChild: Option<SortedLevel or leaf builder>
```

Conceptually, each level owns a sequence of finalized left children plus exactly one mutable rightmost child that future monotonic keys can still affect.

Finalized children are ordinary immutable BTreeNodes and can be shared/published later.

### Leaf append

Maintain one mutable rightmost leaf builder.

```text
append(key,value)
  compare against previous input only
  append to current leaf
  if leaf count == 32:
      split overflow leaf
      freeze left half
      retain right half as new current leaf
      emit (left, pivotKey, pivotValue) upward
```

Because all future keys are greater than the pivot, the frozen left half will never be modified again.

### Propagating a child split

At parent level:

1. the emitted left child becomes the level's next finalized child;
2. append the promoted key/value;
3. the child's retained right half remains the parent's mutable currentChild;
4. if parent reaches 32 keys, split that level;
5. freeze the complete left parent half;
6. propagate its pivot to the next level;
7. retain the right parent half as the active level.

Propagation continues until a level does not overflow.

If the top level overflows, create a new level above it.

### Finalization

At end of input, finalize bottom-up:

1. freeze the active rightmost leaf;
2. attach it as the final child of its parent level;
3. freeze that parent;
4. repeat upward;
5. normalize an empty/single-child top builder if necessary;
6. publish root only after all freezes succeed.

## Complexity target

For strictly increasing unique keys:

- exactly one adjacent-order comparison per input after the first;
- O(n) key/value appends;
- O(n/B) splits;
- O(height) active mutable levels;
- no root-to-leaf search per entry;
- total structural work O(n) for fixed B.

Duplicate Equal entries additionally replace only the active last representative's value and do not add a key.

## Why not ordinary top-down insert for sorted input

Top-down insertion avoids expensive in-node search for monotonic keys but still walks the tree height for every element.

That is acceptable as a first mutable `Collect`, but it is not the final sorted-build experiment.

## Occupancy of the right-spine algorithm

With work overflow 32 and split pivot 16:

```text
left  = 16 keys
pivot = 1 key promoted
right = 15 keys
```

The retained right node receives future entries and quickly fills. Final active right-edge nodes may be less full than interior nodes, which is legal.

Measure occupancy distribution against bottom-up packing.

## Alternative — bottom-up packing

Bottom-up packing can produce denser nodes and potentially fewer levels:

1. collect/stream leaves near target occupancy;
2. choose separator entries for parent levels;
3. repeat until one root remains.

For ordinary B-tree (values in internal nodes), moving separator entries out of leaves must preserve representative/value ownership exactly.

Do not land this first. It has more edge-case logic around final partial groups and duplicate handling.

## SortedInputError

Recommended data shape:

```telos
data SortedInputError<K>(
  previous: K,
  current: K,
  index: Int
)
```

Whether public error values should retain potentially large keys is an API decision. An internal builder may instead retain only index and diagnostic text.

## Error atomicity

A sorted-input failure returns no persistent map.

The source iterator may already have been consumed through the offending element.

All active builders become unreachable; finalized immutable nodes are not published by any map and are reclaimed normally.

## Comparison/callback discipline

After adjacent-order validation determines an entry is strictly increasing, split/freeze/propagation is mechanical and executes no user comparison/equality behavior.

Equal duplicate handling does not compare older tree separators because the only possible equal class is the immediately previous input class.

## Benchmark questions

Compare:

- arbitrary mutable insert + freeze;
- sorted right-spine builder;
- ordinary persistent insertion;
- host BTreeMap ordered insertion.

Record:

- comparisons/input;
- node/storage allocations/input;
- copied entries/input;
- resulting node occupancy;
- total build time;
- freeze/finalization time separately.
