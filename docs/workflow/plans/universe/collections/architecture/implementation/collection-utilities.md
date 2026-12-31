# Standard collection algorithms and utility implementation

## Source map

[The public guide](../../collections/utilities.md) links traversal,
transformations and map operations. The [algorithm module](../../source/universe/collection/algorithms/)
groups sequence comparisons, reordering, deduplication and ordered algorithms.
[Iter](../../source/universe/iteration/iter.telos) exposes the
[adapters](../../source/universe/iteration/adapters/). Existing Map and
MutMap modules in the staged package own view and update operations.

## Capability boundary

Algorithms should target source capabilities where useful:

```text
IndexedSequence
MutableIndexedSequence
ContiguousSequence
Iterate / Iter
Hash
Ord
```

Concrete List/Array/Vector/Slice implementations remain eligible for compiler devirtualization.

Avoid common storage inheritance.

## Stable comparison evidence for one algorithm

### Problem

Sorting and binary search do not retain a long-lived tree, but one invocation performs many comparisons.

Ordinary `<=>` is a live bilateral send. A behavior publication between two comparisons could make one sort/search invocation observe inconsistent order worlds.

### Rule

One comparison-sensitive algorithm invocation captures one canonical ordering evidence/world **after evaluating its source and other ordinary operands, before the first comparison**.

All comparisons belonging to that algorithm invocation use the retained evidence.

Nested user callbacks started by comparison implementations remain ordinary according to DispatchWorld rules.

This is a general C01 consumer:

- sort/stableSort;
- binarySearch;
- lowerBound/upperBound/equalRange;
- min/max/minMax;
- partitionPoint when predicate is order-derived;
- heapify;
- BTree/RangeMap operations.

Do not implement sort using a new comparator convention that disagrees with BTreeMap.

## Ordering algorithms

### stableSorted

Acquire FrozenOrder once on entry, consume the source once into a new
List and sort the private list in ascending order. Each bottom-up merge
pass doubles the run width. Compare the two values at a run boundary
first. Already ordered runs need no copying. Otherwise copy the left run
to reusable scratch storage. Merge forward, taking the left element on a
tie. Stop copying when the left run ends because the right tail is already
in place. Width and end calculations use the remaining length before
adding. This takes O(n log n) comparisons in the worst case and exactly
n − 1 comparisons on a nonempty already sorted list.

### sortInPlace

List exposes no mutation epoch. Keep an entry snapshot and sort a private
copy. Before writing, check the length and every original slot by identity.
Reject a changed list with Error, preserving edits made by comparison code.
An edit restored to identical slot contents is indistinguishable from no
edit. The check does not protect mutable fields inside elements. Comparisons
must keep the order relation stable. After validation, assign only displaced
slots. This gives stable output and O(n) auxiliary storage. A thrown
comparison publishes no writes by the sort.

### Small-run optimization

Insertion sort below a measured run threshold is allowed as an internal algorithm choice **only if comparison callback order is not a documented semantic guarantee**.

If callback count/order remains observable, optimization-on/off differential tests must establish permitted behavior.

### binarySearch

Return an insertion-oriented result rather than only Bool.

The result has two cases.

```telos
data BinarySearchResult {
  Found(_ index: Int)
  InsertAt(_ index: Int)
}
```

This supports:

- exact lookup;
- lower-bound insertion;
- duplicate handling without rerunning search.

Algorithm uses half-open [lo, hi) loop and retained order evidence.

### lowerBound / upperBound

```text
lowerBound(sequence,key) -> Int  // first element >= key
upperBound(sequence,key) -> Int  // first element > key
equalRange -> (start:Int,end:Int)
```

Require source known sorted according to the same logical order contract. This is a caller precondition unless wrapped in a sorted collection type.

No runtime sortedness scan for every call.

### min / max / minMax

Generic Iterate utilities under Ord.

One pass.

`minMax` should compare in pairs later if callback semantics permit; baseline one-by-one is simpler.

## Selection

### nthElement / select

Useful for percentile/statistical workloads.

Semantics:

- may reorder mutable source;
- returns selected value/index;
- no guarantee of full sort.

Start later than sort/search.

Quickselect/introselect is source policy.

## Sequence algorithms

### reverseInPlace

Targets MutableIndexedSequence.

O(n) swaps.

Compiler proven-index facts should eliminate duplicate bounds checks.

### reversed

For arbitrary Iterate:

- returns List in reverse order;
- can collect then reverse.

For persistent Chain/PersistentVector, family-specific efficient versions can exist.

### rotate

```text
rotateLeft(sequence,n)
rotateRight(sequence,n)
```

Baseline triple-reverse algorithm for mutable indexed sequences.

Normalize n once; empty safe.

### copy / copyWithin

Need explicit overlap semantics.

`copyWithin` on one mutable contiguous sequence should behave memmove-like, preserving source-before-overwrite semantics.

A VM bulk slot primitive is permitted only as generic contiguous storage mechanics.

### fill

MutableIndexedSequence source loop.

### startsWith / endsWith

Generic indexed or Iterate pair.

Ordinary equality semantics, not Hash key equivalence.

### lexicographicCompare

Requires Ord evidence and one retained world for the operation.

### mismatch / commonPrefixLength

Useful parser/text/table utility; ordinary equality.

## Deduplication utilities

Names must identify relation/scope.

### deduplicated

Global uniqueness under Hash evidence:

```text
deduplicated<I,T>(source:I) -> List<T>
where T |= Hash
```

Use MutSet<T> as source implementation.

Preserve first representative and encounter order.

### deduplicatedAdjacent

Consecutive equality only, ordinary Eq/public equality as specified.

No Hash requirement.

Useful after sorting and for runs.

### sortedUnique

For already-sorted input under Ord.

Keeps first member of each Ordering::Equal run.

Must use the same retained order evidence as the sortedness contract.

## Iteration adapters

## chunks(n)

Generic adapter:

- n > 0 else ArgumentError;
- yields List<Item>;
- final chunk may be shorter;
- lazy;
- sticky exhaustion.

Cardinality:

```text
Exact(m) -> Exact(ceil(m/n))
UpperBound(m) -> UpperBound(ceil(m/n))
```

For contiguous/indexed sources, a separate view may yield Slice without copying.

Do not make generic chunks promise Slice.

## windows(n)

Generic Iterate implementation uses a RingBuffer-like rolling buffer.

Rules:

- n > 0;
- yields only full windows by default;
- item representation initially List<Item> copy unless a stable view lifetime can be guaranteed.

Contiguous IndexedSequence may expose a zero-copy Slice window view.

Cardinality for fixed source:

```text
max(m - n + 1, 0)
```

## scan(initial,using)

Lazy stateful fold producing intermediate states.

Callback occurs exactly once per yielded upstream item.

The seed is not yielded. A throw consumes the input and leaves the last completed state installed.

## intersperse(separator)

Yields separator between upstream items, never before/after.

Cardinality:

```text
m=0 -> 0
m>0 -> 2m-1
```

with checked arithmetic.

## zipLongest

Separate from StrictZipIter.

The two optional lanes distinguish missing input from a present optional element.

```text
(left: Option<L>, right: Option<R>)
```

Ends when both lanes exhaust.

No mismatch error.

## PeekableIter

One-item cache.

Operations:

- peek -> Option<Item>
- next -> Option<Item>

Peek must not invoke upstream next more than required.

Sticky exhaustion stored explicitly.

## repeat / repeatWith

Unbounded source constructors.

Compiler boundedness must classify them as provably unbounded.

`take(n)` makes them bounded.

No eager Collect without a bounding adaptor.

## Keyed utilities

### mapValues

Persistent Map transform:

```text
mapValues<U>(f:(K,V)->U) -> Map<K,U>
```

Preserve:

- key representatives;
- key encounter order;
- key evidence lineage.

Do not rehash keys if callback-free cached-hash rebuild can preserve evidence.

Correctness baseline may use MutMap builder only after R006 conversion evidence is explicit.

### filterEntries

Preserve relative encounter order of survivors.

### filterKeys / filterValues

Thin wrappers over filterEntries.

### compactMapValues

Callback returns Option<U>; None removes key.

### keysSet

Result Set<K> should preserve Map key representative/order and same key evidence.

A callback-free conversion path can share/rebuild from cached hashes.

### valuesList

Encounter-order materialization.

The Map size can guide allocation. An explicit capacity reservation would add a new failure boundary.

### inverted grouping

Do not provide a Map inversion returning Map<V,K> unless one-to-one uniqueness is checked.

Existing Bijection is the lawful one-to-one structure.

For grouping inversion, name semantics explicitly:

```text
groupedByValue -> MultiMap<V,K>
```

when MultiMap exists.

## Map mutation helpers

Source-first APIs:

```text
update(key, with: (Option<V>) -> Option<V>)
update(key, default: V, with: (V) -> V)
getOrInsert(key, default: () -> V)
remove(key, if: (V) -> Bool)
```

### Callback law

Both update forms call the callback once after reading the current value.
A default factory runs only on a miss. Conditional removal calls its predicate
only on a hit. A thrown callback cancels the outer edit. Check the mutation
version after a successful callback and before any commit, even on a rejected
removal. Reentrant edits survive the rejected outer write.

### Hash callback counts

A source implementation may hash/compare twice around the user callback.

Do not introduce a native mutable-entry handle merely to save the second lookup.

Future internal probe token is allowed only if:

- non-forgeable and nonescaping;
- tied to collection mutation version;
- tied to retained key evidence/world;
- invalidated by reentrant structural mutation;
- does not expose physical slots.

## View types

`MapKeysView`, `MapValuesView` and `MapEntriesView` hold immutable owners.
Their MutMap peers retain a live owner. Each traversal takes a fresh cursor
with the original map's checks. Creating a view copies no entries. Existing
one-shot selectors keep their cursor return types. Reversed indexed views
and zero-copy batch views still need an aliasing contract.

## Compiler optimization

### Proven index

Ordering/sequence algorithms are a primary consumer of canonical range proofs.

Loops like:

```text
i < n
sequence.at(i)
```

should lower to proven storage reads after D031 public access migration.

### Stable evidence specialization

Frozen Ord/Hash evidence may become direct/final calls under the same retained world.

### Cursor fusion

Adapter chains may fuse only when callback order and sticky exhaustion are preserved.

### Cardinality

Use the private cardinality/reservation domains from `iteration-cardinality.md`.

### Product scalarization

Eliminate transient:

- BinarySearchResult when immediately matched;
- indexed tuple items;
- zipLongest labeled pair;
- Map iteration entry tuples when immediately projected.

## Static evaluation

Pure closed algorithm invocations can run statically when all callbacks/evidence are static-evaluable.

Targets:

- sorted constant tables;
- binary-search tables;
- deduplicated keyword lists;
- EnumMap initializers;
- static BTree/radix construction.

No second compile-time algorithm implementation.

## Failure semantics

- invalid chunk/window size raises ArgumentError before consuming source;
- compare/hash/callback error stops at the same logical callback;
- in-place sort performs no permutation writes until comparison and slot validation complete,
- persistent-returning utilities publish only after successful construction;
- advisory reservation failure is invisible.

## Tests

### Ordering

- empty/one/two;
- duplicates;
- already sorted/reverse/random;
- stable equal-key payload order;
- custom Ord callback trace;
- W1/W2 publication behavior;
- comparison failure at each merge/search location;
- optimization on/off.

### Sequence

- rotate sizes 0/1/N;
- overlapping copyWithin;
- live mutable value replacement during callback where allowed;
- negative/invalid counts.

### Adapters

- sticky exhaustion;
- callback counts;
- throwing callback;
- unbounded repeat + take;
- strict zip remains distinct from zipLongest.

### Keyed

- representative/order preservation;
- no key callback rerun on callback-free conversion paths;
- R006 W1/W2 evidence tests;
- mutable reentrancy.

## Performance

Benchmark algorithms against the host only as a labeled ceiling.

Primary comparison is:

```text
pure source baseline
+ final/trait inlining
+ proven-index
+ frozen evidence specialization
+ cursor/product scalarization
```

This quantifies how far generic compiler mechanisms can carry Telos-authored policy before considering any lower-level mechanical seam.

## Promotion criteria

A utility is Universe-standard only when:

1. semantics apply across multiple concrete collection families;
2. relation/evidence is explicit;
3. callback/failure order is specified;
4. source implementation exists or is straightforward;
5. runtime assistance, if any, is generic mechanics;
6. tests include optimized/unoptimized equivalence.
