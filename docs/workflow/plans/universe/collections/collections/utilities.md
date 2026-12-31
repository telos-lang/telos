# Traversal, transformations and map edits

## Work with a cursor

Import `Iter` for the adapters and `Iterate` for the source. Calling `iter`
on a collection starts another traversal. Retaining a cursor preserves its
position.

```telos
from universe.iteration import Iter, Iterate

let samples = List<Int>()
samples.append(2)
samples.append(5)
samples.append(1)
let sums = samples.iter.scan(0, using: |sum, x| sum + x).peekable
let first = sums.peek
let same = sums.next
let pair = samples.iter.windows(2).next.unwrap
```

Both options contain 2. The next sum is 7. Editing the returned pair
leaves the input and later windows unchanged.

| Call on an Iter | Behavior | Retained working storage |
| --- | --- | --- |
| `chunks(n)` | Independent lists of up to n items, including a short tail. A full chunk does not read ahead | Current chunk |
| `windows(n)` | A full list every step. Short inputs yield nothing | n circular slots, plus each new result |
| `scan(seed, using: combine)` | One updated state per item. The first output incorporates the first input | Current state |
| `intersperse(separator)` | One separator between adjacent items, none on either end | One pending item |
| `peekable` | Repeated `peek` observes the next item. `next` consumes it | One cached item |
| `zipLongest(other)` | Continue until both cursors end. Each labeled lane holds its own Option | One pending left item and two end flags |

Both width arguments must be positive. Invalid widths throw ArgumentError
before the first pull. Exhaustion is permanent. If a scan callback throws,
the cursor has consumed that input and retains the last completed state.
The [longest-pair probe](../probes/longest/src/main.telos) has a separate
[compiler gate](../STATUS.md). Ordinary `zip` still requires equal lengths.

## Use a named algorithm

The functions live in `universe.collection.algorithms`. Import their selectors
explicitly. Each input cursor advances at most once through its sequence.

```telos
from universe.collection.algorithms import frequencies(_), deduplicated(_)
from universe.collection.algorithms import rotateLeft(_, _), copyWithin(_, from, to, count)

let counts = frequencies(samples)
let distinct = deduplicated(samples)
rotateLeft(distinct, 1)
copyWithin(distinct, from: 0, to: 1, count: 2)
```

With the samples above the final list is `[5, 5, 1]`. Copy validates both
spans first, then chooses a direction that preserves overlapping source
values. An empty span may start at the end.

| Functions | Contract |
| --- | --- |
| `startsWith`, `endsWith` | Empty patterns consume no input. Prefix comparison stops at the first failure or full match. Suffix comparison retains a rotating tail the length of the pattern |
| `mismatch`, `commonPrefixLength` | First differing zero-based index as an option, or the number of matching pairs. A length difference counts as a mismatch |
| `deduplicated`, `frequencies` | Hash equivalence, first representative and encounter order. Return a List or an immutable Map of counts |
| `deduplicatedAdjacent` | Ordinary equality, one result per run, constant auxiliary storage |
| `reversed` | Copy a finite source to a new List in reverse order |
| `reverseInPlace`, `rotateLeft`, `rotateRight`, `fill`, `copyWithin` | Edit a List with constant auxiliary storage. Signed rotations reduce modulo length. Empty lists accept any distance |

## Read and update maps

```telos
from universe.collection import MutMap

let counts = MutMap<String, Int>()
let names = counts.keyView
let total = counts.update("green", default: 0, with: |n| n + 1)
let first = counts.freeze
let current = counts.getOrInsert("blue", default: || 1)
let green = first.filterValues(|n| n > 0)
```

The view now sees two keys. The frozen map has one. Both Map and MutMap
offer `keyView`, `valueView` and `entryView` with `size`, `isEmpty` and a
fresh `iter` each time. Key and entry views support `containsKey` and
`containsEntry`. A live view follows its writable owner. Its active cursors
keep the owner's mutation checks. Use `valuesList` for an independent copy.
The existing `keys`, `values` and `entries` properties return one-shot cursors.

The persistent filters `filterKeys`, `filterValues` and `filterEntries`
visit entries in encounter order and remove rejected keys from the existing
map lineage. A filter accepting every entry returns the original map.

| MutMap operation | Callback and result |
| --- | --- |
| `getOrInsert(key, default: make)` | Call make once on a miss. Return the selected value |
| `update(key, default: initial, with: change)` | Transform the stored value or initial value once. Return the new value |
| `update(key, with: change)` | Change receives the old option. Its result sets or removes the mapping and is returned |
| `remove(key, if: predicate)` | Test a present value once. Return the removed value as an option |

A thrown callback cancels the outer write. If the callback changes the
owner's version, the outer operation raises ConcurrentMutation before
committing. Any edits already made by the callback remain visible.

## Sort and search under a retained order

The [public entry points](../source/universe/collection/algorithms/ordering.telos)
require R001. Each call captures one comparison capability. The
[ordered consumer](../probes/ordered/src/main.telos) exercises these selectors
when that runtime contract is present. The independent [owner test](../source/tests/ordering_checks.telos)
checks the [underlying algorithms](../source/universe/collection/algorithms/ordering_core.telos).

```telos
from universe.collection.algorithms import stableSorted(_), equalRange(_, _), binarySearch(_, _)

let input = List<Int>()
input.append(7)
input.append(2)
input.append(2)
let ordered = stableSorted(input)
let twos = equalRange(ordered, 2)
let gap = binarySearch(ordered, 5)
```

The range has `start = 0` and `end = 2`. The search returns
`BinarySearchResult::InsertAt(2)`. An exact match returns
`BinarySearchResult::Found(index)` for the first matching position.

- `stableSorted(source)` reads a finite iterable once. `sortInPlace(list)`
  writes the stable ascending permutation to the supplied List. Both use
  bottom-up merge sort with O(n log n) worst-case comparisons and O(n)
  working space. Already ordered input takes n − 1 comparisons for n > 0.
- The in-place sort compares private copies. A throw publishes no sort
  writes. It rejects a change in length or slot identity before commit.
  List has no write epoch. Restoring every slot before validation is
  indistinguishable from leaving the list alone. Keep keys stable throughout.
- `lowerBound` finds the first value at least as large as the query.
  `upperBound` finds the first larger value. Both return the list size
  when no such value exists. These bounds, `equalRange` and `binarySearch`
  take O(log n) comparisons. Keep the list sorted under the same order
  and unchanged during each call.
- `min`, `max` and `minMax` each consume a source once. They return the
  first representative on ties and None for empty input. The combined
  result has labeled `min` and `max` fields.
