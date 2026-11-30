# Existing collection performance assistance

## Principle

Existing Universe collections should benefit from the same source-first optimization program as the new B-tree family.

Do not use new collection types as an excuse to leave accidental costs in mature types.

## List

### Current semantic seam

`List.rawReplaceSlice(start,end,replacementList)` is the one ratified variable-length mutation primitive.

Public source methods intentionally derive prepend/insert/remove/pop/clear from that seam.

### Problem

Several source methods allocate short-lived temporary Lists only to pass zero or one replacement values:

```text
prepend(value)
insert(value, at:i)
remove(at:i)
popFirst
popLast
clear
```

### Compiler optimization — splice argument scalarization

Recognize non-escaping replacement-list construction in the compiler before heap allocation.

Conceptual IR:

```text
ListSpliceReplacement
  Empty
  One(Value)
  ExistingList(ObjRef)
```

The public/native selector remains `rawReplaceSlice(_,_,_)`.

Lowering may dispatch internally to one existing primitive implementation with an unboxed replacement lane.

Correctness requirements:

- self-splice through an actual existing List still snapshots correctly;
- temporary scalarization cannot change allocation-observable behavior if allocation identity is not exposed;
- ResourceLimit behavior must be preserved or specified;
- callbacks are not introduced into the mechanical splice.

### Runtime optimization inside the existing primitive

For the scalarized shapes:

- Empty, `start == end` -> no-op;
- Empty, `end == len` -> truncate;
- Empty, one removed -> `Vec::remove`;
- One, `start == end` -> `Vec::insert`;
- One replacing one -> direct indexed set;
- general -> `Vec::splice`.

This is implementation specialization inside one admitted semantic primitive, not primitive-floor growth.

### Other List opportunities

- reserve propagation from `List.withCapacity` through source collectors;
- compiler recognition of exact-size Iterate sources when boundedness metadata proves size;
- avoid repeated `size` sends inside loops after final/native getter inlining;
- iterator devirtualization for concrete List loops;
- bounds-check elimination for canonical `while i < size { rawAt(i) }` loops.

## IndexedDict and OrderedSet

### Current accidental cost

Heap implementations clone the complete entries Vec and rebuild `HashMap<hash, Vec<slot>>` after many positional edits.

The semantic operation is already O(n) because Vec slots move, but cloning and full index reconstruction add avoidable allocations and hash-table churn.

### Incremental position index

`source/telos-core/heap/position_index.rs` specifies a reusable helper.

After Vec mutation:

- insertion: increment positions >= inserted slot; register new slot;
- removal: delete removed position; decrement positions > slot;
- move: apply exact remove+insert position permutation;
- replacement with changed hash: move one slot between hash buckets.

Hash callbacks are **not rerun**. Cached hashes remain authoritative.

### Expected gain

- no cloned entries Vec;
- no rebuilt HashMap allocation per positional edit;
- no rehash of unchanged entries;
- same O(n) positional movement and slot repair;
- lower peak memory and GC/native allocator pressure.

### Further representation experiment

If position repair remains dominant for large collections, evaluate stable EntryId + separate order sequence.

Do not jump there before measuring the incremental-repair baseline.

## StringBuilder

### Current gaps

- constructor capacity argument ignored;
- reserve is a no-op;
- chunks stored in `List<Dynamic>`;
- every tiny append creates/retains a separate String chunk;
- final rawJoin processes all chunks.

### Stage 1 source fix

Use `List<String>` rather than `List<Dynamic>` after converting input to String at append boundary.

This narrows storage and makes type specialization easier.

### Stage 2 pending-byte chunk

Maintain:

```text
completed: List<String>
pending: Bytes or reusable byte builder
pendingBytes
totalBytes
```

Small strings/chars copy into pending; large String arguments may be retained directly after flushing pending.

`reserve` should reserve pending/completed capacity where meaningful.

### Stage 3 compiler assistance

Lower obvious immutable String `+` chains/interpolation into one builder region when expression evaluation order and `toString` callback semantics are preserved.

Do not change `StringBuilder.toString -> String`.

## RangeMap

### Stable ordering

Persistent AVL topology has the same behavior-world issue as BTreeMap. Migrate its ordered comparisons to retained stable evidence once C01 exists.

### Validation

Add internal validator:

- interval validity/nonempty;
- strict non-overlap/order;
- height exactness;
- AVL balance;
- cached size if introduced.

### Representation

Do not rewrite to BTreeMap automatically.

RangeMap operations exploit interval-specific split/join and boundary crossing. Benchmark an augmented B-tree only if RangeMap workloads show node-per-entry overhead matters.

## Proven indexed access across existing sequence types

Many source methods establish a valid normalized index and then invoke a raw primitive that repeats normalization and bounds checking.

Targets:

- List;
- Array;
- Bytes;
- Vector;
- Slice;
- Buffer;
- C02 FrozenStorage/BoundedStorage.

The compiler should carry an alias-sensitive `ProvenIndex` fact and remove duplicate validation through ordinary primitive inlining if possible. If the native-call boundary remains opaque, a generic VM-private proven-indexed read is permitted; no Telos-visible unchecked selector is.

Mutable-length List/Buffer proofs are invalidated by any possible aliased length mutation.

See `proven-indexed-access.md` and P12.

## MutableBag iteration consistency

MutableBag is not merely a performance cleanup. Its current live positional iterator lacks the mutation-version contract established by MutMap/MutSet.

Required alignment:

- monotonic version on every successful non-no-op count/membership mutation;
- fail-fast value and entries iterators;
- exhausted iterators remain exhausted after later mutation;
- zero-count/absent/no-op changes do not invalidate;
- version changes only after successful commit.

See `mutable-bag.md` and P13.
## Bag and Bijection

Current `rawKeys` snapshot iterators are callback-safe but allocate O(n) Arrays.

Optimization order:

1. benchmark snapshot allocation;
2. if material, expose a **generic persistent-hash traversal cursor substrate**;
3. migrate Map/Set/Bag/Bijection where useful;
4. keep user callbacks outside native cursor advancement.

Do not add `Bag.rawNext` / `Bijection.rawNext` one-off primitives.

## Array / Vector / Slice

### Capability unification

Create source traits rather than inheritance:

```text
trait IndexedSequence {
  type Item
  size -> Int
  get(_ index:Int) -> Option<Item>
}

trait MutableIndexedSequence where Self |= IndexedSequence {
  set(_ index:Int,_ value:Item) -> Unit
}

trait ContiguousSequence where Self |= IndexedSequence {
  slice(...)
}
```

Exact spelling should follow Telos associated-type conventions.

### Compiler value

Concrete final/native implementations can devirtualize these trait calls while generic algorithms remain source-authored once.

## Bytes

Bytes is a mutable host-facing octet buffer and should remain distinct from text.

Potential improvements:

- generic copy/fill vectorization inside existing native seams;
- zero-copy immutable byte views only if lifetime/alias rules are explicit;
- avoid Bytes<->List conversion in internal algorithms;
- reuse future generic packed-word storage for BitSet only if semantics match.

## Iteration specialization

Source-level iteration is a major collection hot path.

Compiler opportunities:

### Concrete cursor devirtualization

For final concrete `Iterate` implementations known at compile time, inline:

```text
source.iter
cursor.next
```

subject to ordinary dispatch-world/finality rules.

### Loop fusion

For source combinator chains where effect order is provably unchanged:

```text
source.map(f).filter(p).toList
```

may lower to one loop and one builder.

This is a general Iterate optimization, not collection-specific.

### Exact-size propagation

Introduce/derive an `ExactSizeIterate` capability only if it has semantic value beyond optimization.

Otherwise compiler boundedness facts may privately propagate exact sizes to reserve builders.

## Builder specialization

Many collection transformations follow:

```text
result = List<T>()
for x in source { result.append(...) }
```

Compiler can:

- reserve exact/upper-bound capacity from source facts;
- scalar-replace tiny result builders that never escape;
- devirtualize raw push;
- elide repeated bounds/capacity reads.

## Static evaluation

Pure source collection transformations over static closed values should become eligible for compile-time evaluation as the static evaluator grows.

Targets:

- small BTreeMap construction;
- BitSet constants;
- sorted tables;
- Rope assembly from static fragments.

Do not create separate compile-time collection implementations.

## Effect discipline

Optimizations may alter allocation and internal sends but must not reorder observable user callbacks.

Particularly sensitive:

- key hash/equality;
- ordering comparisons;
- `toString` conversion in builders/renderers;
- predicate/map closures;
- iterable advancement.

Every fusion/specialization must define its callback-order preservation rule.
