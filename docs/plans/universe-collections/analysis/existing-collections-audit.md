# Existing Universe collections audit

## Scope

This audit looks at the current collection/text implementations as design and performance inputs for the new source-first collection program.

It does **not** authorize rewriting stable collection semantics. Every proposed optimization must preserve the current public contract or be handled as an explicit language/library design change.

## Cross-cutting rule

TDR-0017 fixes the native primitive floor and explicitly names collections as source-authored protocol above native storage. TDR-0018 gives List the canonical pattern: native array storage plus Telos protocol. TDR-0075 admits one general variable-length List splice seam instead of native primitives per mutation verb.

Therefore:

> Performance work should improve generic representation/mechanical seams and compiler lowering, not move collection algorithms into Rust.

## Summary

| Type | Current representation / policy | Main strength | Main issue / opportunity | Priority |
| --- | --- | --- | --- | --- |
| `List<T>` | native `Vec<Value>` storage, Telos protocol | excellent general mutable sequence baseline | temp Lists around `rawReplaceSlice`; current live implementation can revive after `None` unless `_done` is added; mutation-before-exhaustion behavior remains unspecified by List spec | P0 mechanics + sticky exhaustion |
| `Array<T>` | fixed native indexed storage | predictable size/indexing | source and primitive can duplicate index normalization/bounds work; capability/API overlap with List/Vector | P1 compiler |
| `Vector<T,N>` | immutable native dense storage, static extent | exact compile-time dimension | repeated source+primitive index proof can be optimized; cannot represent runtime-sized persistent vector | P1 compiler |
| `Slice<T>` | read-only contiguous view | non-copying subrange | repeated source+primitive index validation; generic view/index protocols are weak | P1 compiler |
| `Buffer<T>` | bounded mutable native storage | explicit live current-prefix traversal, ideal builder substrate | C02 insert/remove/freeze gap; iterator needs terminal `_done`; mutable-length indexed proofs must preserve live prefix semantics | P0 / C02 |
| `Map/Set` | persistent native HAMT + encounter-order index | mature semantics, stable representatives | intentionally native policy; benchmark against, do not copy architecture into sorted collections | reference |
| `MutMap/MutSet` | mutable native keyed storage | mature mutation/version semantics | provide iterator/version model for new mutable collections | reference |
| `Bag` | persistent HAMT native substrate, algebra in Telos | good source/native split | key snapshots allocate Array; could gain lazy distinct-entry iterator eventually | P2 |
| `MutableBag` | mutable native multiset with reentrant Hash/Eq lock | explicit live-iteration contract | live mutation can alter later observations; current cursor also needs sticky exhaustion; fail-fast alternative requires R005 | P0 exhaustion + semantic design |
| `Bijection` | dual persistent hash roots | O(1) inverse, strong invariants | `rawKeys` snapshot iteration allocates; direct persistent iterator could remove snapshot | P2 |
| `IndexedDict` | `Vec<Entry>` + hash->positions | position + key lookup | positional edits clone/rebuild index; live growable iterator can revive after exhaustion | P0 |
| `OrderedSet` | `Vec<Entry>` + hash->positions | position + membership | positional edits clone/rebuild index; live growable iterator can revive after exhaustion | P0 |
| `RangeMap` | pure Telos persistent AVL | proof source algorithms can be viable | ordering is live `<=>`; source tree/node docs and validation can improve; BTree substrate may eventually supersede some mechanics | P1 |
| `Range/Interval` | source/native boundary algebra | rich interval semantics | repeated comparisons are live; stable ordering evidence may matter for persistent ordered structures using Interval | P1 |
| `Bytes` | fixed-length native octet buffer | efficient host/byte I/O, zeroization | source and primitive duplicate index normalization; must not be repurposed as growable StringBuilder storage | P1 compiler |
| `StringBuilder` | List<Dynamic> chunks + final rawJoin | source-level accumulation | capacity hint/reserve are no-ops; Dynamic chunk lane; many tiny chunks cause object/list overhead | P0 text |
| `String/Substring` | contiguous UTF-8 string + zero-copy contiguous view | mature UTF-8 indexing | `Text` hardcodes `asSubstring -> Substring`, blocking non-contiguous text like Rope | P0 text |

## P0 — List mutation mechanics

### Current behavior

`List.prepend`, `insert`, `remove`, `popFirst`, `popLast`, and `clear` construct one-element/empty temporary Lists and call `rawReplaceSlice`.

This preserves the intentionally narrow primitive floor, but it has avoidable source-level allocation overhead.

### Do not do

- do not add native `rawPrepend`, `rawRemove`, `rawPop*` selectors;
- do not move the public methods into Rust;
- do not create collection-specific bytecodes.

### Improvement paths

#### A. Compiler scalar/escape elimination for tiny replacement Lists

Recognize the common pattern:

```text
tmp = List<T>()
tmp.rawPush(value)
receiver.rawReplaceSlice(i,i,tmp)
```

and eliminate the intermediate heap List when the temporary does not escape.

The lowered operation still targets the **existing general splice semantic seam**.

Potential lowering representation:

```text
List splice input lane
  Empty
  One(Value)
  ExistingList(ObjRef)
```

This is compiler/VM implementation detail, not a new Telos selector.

#### B. General list-builder scalarization

The same optimization should benefit short list literals, argument packing, and collection transforms that build a known-small temporary List.

#### C. Fast splice implementation

`ListObject::replace_slice` already delegates to `Vec::splice`. Profile small insertion/removal and consider specialized internal Rust branches (`insert`, `remove`, `truncate`) *inside the existing primitive* without changing the surface.

## P0 — IndexedDict / OrderedSet positional mutation

### Current behavior

Both heap types clone the complete entries Vec and call `build_index(&entries)` for insertion/move/removal/replacement.

That makes positional edits O(n) as expected for Vec movement **plus another full allocation and complete index reconstruction**.

### Better representation choices

#### Option A — in-place Vec edit + incremental index repair

Keep current representation and update only affected position buckets.

For an insertion/removal/move affecting interval `[a,b]`, adjust stored slot numbers in that range.

Pros:

- smallest semantic change;
- no new native surface;
- no additional heap type.

Cons:

- hash buckets still contain positions and every shifted element requires index adjustment;
- worst-case still O(n), but avoids cloning/rebuilding.

#### Option B — stable entry IDs + order structure

Represent:

```text
entriesById: dense/slab entry store
keyHash -> EntryId
order: indexed sequence of EntryId
```

Moving reorders IDs without rehashing entries.

Removal must manage ID reuse safely.

Pros:

- move no longer rebuilds key hash index;
- separates membership identity from position.

Cons:

- one extra indirection;
- order insertion/removal remains O(n) with Vec;
- more GC/reference bookkeeping.

#### Option C — order-statistic tree / chunked gap sequence

Only consider if workloads actually need frequent large positional edits.

A B-tree/gap-buffer order sequence can make insert/move sublinear, but complexity is much higher.

### Recommended sequence

Start with Option A and benchmark. It should remove the clearest accidental cost without changing object semantics.

## P0 — StringBuilder

### Current behavior

- stores `List<Dynamic>` chunks;
- `capacity` constructor ignores its argument;
- `reserve` is a no-op;
- finalization calls `String.rawJoin(_chunks)`;
- every tiny append becomes another List element/String object.

### Improvement

The first source cleanup is now concrete: retain `List<String>`, not `List<Dynamic>`, because every append already performs exactly one String conversion before storage. Keep byte capacity/reserve as non-observable hints rather than pretending List element capacity is byte capacity.

The current `String.rawJoin` primitive also snapshots the List into a temporary `Vec<Value>`. The replacement draft performs two callback-free immutable passes, validates every element as String, accumulates byte length with overflow checking, and allocates only the final String.

A later measured stage may introduce a compiler-private StringBuildRegion or generic unpublished byte construction buffer. Do **not** repurpose fixed-length/zeroized `Bytes`, and do not make StringBuilder a native Rust policy object.

### Language/compiler assistance

For interpolation and known string concatenation chains, lower into one source-visible builder region so repeated `+` does not create intermediate Strings.

This should be generic string-concatenation optimization, not special-casing collection render methods.

## P1 — RangeMap

`RangeMap` is valuable proof that balanced persistent trees can live in Telos source.

Improvements:

- use the same stable ordered evidence strategy as BTreeMap if RangeMap persists topology across behavior publication;
- add recursive AVL invariant validation;
- replace `entries -> Array` snapshot as the primary traversal path where possible; `RangeMapIter` already has lazy traversal and should be preferred;
- benchmark replacing AVL node-per-entry layout with a B-tree interval index only after semantic parity and overlap workloads justify it.

Do not automatically rewrite RangeMap on top of BTreeMap: interval overlap/removal uses interval-specific split/join behavior and may favor a dedicated augmented tree.

## P1 — runtime-sized persistent sequence gap

`Vector<T,N>` is an exact statically dimensioned immutable sequence. It should remain that.

The Universe currently lacks a general runtime-sized persistent indexed sequence with efficient append/update.

Candidate future type:

```text
PersistentVector<T>
```

or a stronger name chosen to avoid confusion with static `Vector<T,N>`.

Likely source representation:

- 32-way bit-partitioned trie;
- small tail chunk;
- structural sharing;
- optional transient mutable builder.

VM assistance should be limited to reusable immutable dense node storage and efficient indexed slot mechanics.

## P1 — Deque

The current plan's two-List Deque remains the correct first implementation.

Before adding a ring-buffer primitive:

- benchmark endpoint operations;
- eliminate avoidable List temporary allocations;
- measure rebalance frequency/copy cost.

If needed, a **generic circular dense storage** abstraction is preferable to a Deque-native object.

## P1 — BinaryHeap

Pure Telos + List is sufficient semantically.

Potential improvements:

- bulk `heapify` O(n);
- `pushPop` and `replaceTop` specialized source algorithms;
- retain stable ordered evidence;
- compiler-inlined indexed List reads/writes and FrozenOrder comparisons.

No native heap policy.

## P0 semantic design — MutableBag iterator consistency

`MutableBag` already protects against reentrant structural mutation during Hash/Eq callbacks, but unlike `MutMap` and `MutSet` it does not carry a monotonic mutation version.

The authoritative `MutableBag` spec currently declares live iteration, so this is **not** an implementation defect that can be changed silently. Its iterators read live positional slots and live occurrence counts. Therefore:

- removing one distinct member can shift every later slot;
- increasing/decreasing a count changes the repeated-value sequence;
- mutation between `next` calls can silently skip/repeat/change observations.

Proposed R005 fail-fast migration:

- amend the authoritative MutableBag iteration contract;
- add `version: u64` to `MutableBagObject`;
- bump on every successful non-no-op change to logical multiset/entry sequence;
- add internal `mutationVersion` / `rawAssertVersion` bridges;
- make both value and entries iterators fail fast;
- preserve the `Iter` exhaustion law: once `None` is observed, later mutation does not resurrect the iterator.

See `architecture/implementation/mutable-bag.md`.

## P1 compiler — proven indexed access

Across List/Array/Bytes/Vector/Slice/Buffer, source often normalizes/checks an index and the native raw access repeats that work.

Important existing contracts differ:

- List/Array/Bytes raw reads return absence sentinel out of range;
- Vector/Slice/Buffer raw reads fail out of range.

This is not a correctness bug in Array/Bytes/List—their raw primitives already normalize safely—but it is avoidable repeated work.

Preferred optimization:

- compiler proves canonical `0 <= i < size`;
- mutable-length receiver proofs are invalidated by possible aliasing length changes;
- lower to ordinary inlined primitive mechanics when possible;
- otherwise use one generic VM-private proven indexed read;
- no public `uncheckedAt`/unsafe selector.

See `architecture/implementation/proven-indexed-access.md`.
## P2 — Bag / Bijection iteration

Both currently obtain callback-free key snapshots for source-level iteration.

That is safe but allocates O(distinct keys) temporary Arrays.

Potential future native-storage seam:

- an opaque callback-free persistent-trie cursor exposed through a generic iterator primitive substrate, not Bag/Bijection-specific key snapshots.

This should only happen if profiling shows snapshot allocation is important. The current API is simpler and already ratified.

## P2 — Array / Vector / Slice convergence

These types have overlapping indexed read behavior.

Potential source protocol work:

```text
IndexedSequence<T>
ContiguousSequence<T>
MutableIndexedSequence<T>
```

Benefits:

- common algorithms can compile once against capabilities;
- compiler can specialize final/native concrete implementations;
- clearer distinction between owning storage and Slice views.

Do not force a common inheritance class merely for code reuse; traits/capabilities are the better semantic fit.

## P2 — BitSet growth

The draft now includes source-level union/intersection/difference/symmetric-difference plus subset/disjoint relations and source popcount via `x & (x - 1)`.

Remaining measured follow-ups:

- member iterator;
- general `countTrailingZeros`/`popcount` Int lowering only if broadly justified;
- optional immutable peer using FrozenStorage<Int>;
- packed/native word representation only if List<Int> overhead is material.

## Text/Rope finding

The current `Text` trait is not general enough for non-contiguous text because it requires:

```text
asSubstring -> Substring
```

and Substring is explicitly backed by one String.

A Rope implementation must not claim `Text` conformance by flattening on `asSubstring`; that would turn a documented non-allocating view operation into hidden O(n) allocation.

See `collections/rope.md` and `architecture/implementation/rope.md`.

## Priority order

1. C01/C02 sorted-collection substrate;
2. List temporary-elimination + generic dense-storage optimization;
3. IndexedDict/OrderedSet accidental full-copy/index-rebuild removal;
4. StringBuilder + Rope/Text abstraction;
5. persistent runtime-sized vector;
6. RangeMap stable-order/invariant pass;
7. snapshot-iterator optimizations only when measured.
