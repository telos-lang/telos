# Compiler-private iteration cardinality

## Motivation

`Collect for List` and `IterSupport.collect` currently allocate an empty List and grow it as items arrive, even when the compiler can know or bound the number of produced elements.

Public `ExactSizeIterate` is not yet justified. The compiler can carry cardinality as a private optimization fact.

## Fact domain

Use a conservative lattice:

```text
IterationCardinality
  Exact(IntExpr)
  UpperBound(IntExpr)
  Unknown
```

Optional later extension:

```text
Range { lower, upper }
```

only if a concrete optimization needs the lower bound.

Facts must describe the number of **successful yields before ordinary exhaustion**. A pipeline that is known to throw before normal exhaustion should not be mislabeled Exact merely because its upstream sizes are known.

## Sources

### Exact

When source size is stable/observed at iterator creation:

- Vector<T,N> -> exact N;
- Array -> exact size;
- Slice -> exact size;
- Bytes -> exact size;
- immutable Map/Set/BTreeMap/BTreeSet/PersistentVector/Rope chunks -> exact logical cursor count where the iterator's item unit matches size;
- MutMap/MutSet -> exact initial size for **ordinary successful exhaustion**, because any successful structural mutation aborts the active cursor through the version guard rather than changing the number of ordinary yields.

Do **not** classify current `List` or `Buffer` size as semantic cardinality:

- current List source re-reads `size` at each `next`, so append/remove during traversal can change the number of yields; the List spec itself does not impose a stronger mutation rule;
- Buffer explicitly specifies live current-prefix iteration; initial `size` is neither exact nor an upper bound, although fixed `capacity` is a semantic upper bound;
- MutableBag is live under the current authoritative spec; if R005 adopts fail-fast semantics, it may then use the MutMap/MutSet exact-on-ordinary-exhaustion rule.

### Unknown

- arbitrary user-defined Iterate/Iter;
- generators/fibers without a cardinality proof;
- flatMap with arbitrary mapper;
- callback-controlled termination.

## Adaptor transfer rules

### map / inspect / enumerate-like one-to-one adaptors

```text
Exact(n)      -> Exact(n)
UpperBound(n) -> UpperBound(n)
Unknown       -> Unknown
```

provided the adaptor itself yields exactly one output per successful upstream yield unless a callback throws.

A throwing callback does not invalidate the reservation hint; it only means collection construction aborts before using all reserved space.

### filter / filterMap

```text
Exact(n)      -> UpperBound(n)
UpperBound(n) -> UpperBound(n)
Unknown       -> Unknown
```

### take(n)

For nonnegative validated n:

```text
Exact(m)      -> Exact(min(m,n))
UpperBound(m) -> UpperBound(min(m,n))
Unknown       -> UpperBound(n)
```

### takeWhile

```text
Exact(m)      -> UpperBound(m)
UpperBound(m) -> UpperBound(m)
Unknown       -> Unknown
```

### skip(n)

```text
Exact(m)      -> Exact(max(m-n,0))
UpperBound(m) -> UpperBound(max(m-n,0))
Unknown       -> Unknown
```

### skipWhile

Preserves only the upstream upper bound.

### strict zip

If both lanes are exact and equal:

```text
Exact(n) × Exact(n) -> Exact(n)
```

If exact lengths are known unequal, the iterator is known to end by `ZipLengthMismatchError`, not ordinary exhaustion. Do **not** rewrite that into an eager error if doing so would change upstream/callback evaluation timing.

For reservation, `UpperBound(min(left,right))` is safe before the eventual mismatch.

Otherwise combine upper bounds conservatively.

### flatMap / flatten

Unknown by default.

Future specialization may multiply by a statically proven fixed output count, but only when mapper invocation/result semantics make that proof explicit.

## Mutable source rule

Semantic cardinality and allocation heuristics are different compiler facts.

For fail-fast mutable iterators:

- initial size may be `Exact` for the path that reaches ordinary exhaustion;
- the mutation-version guard still executes exactly as source semantics require;
- the exact-size fact never removes version checks or rewrites a mutation failure into ordinary exhaustion.

For live mutable iterators:

- initial `size` is **not** semantic cardinality;
- compiler may carry it separately as a non-semantic reservation heuristic;
- loop termination continues to observe the live source exactly as the source iterator does;
- stable capacity may be a true upper bound where the collection contract fixes capacity (Buffer).

## Reservation hints versus cardinality

Use a second private fact domain for heuristics that are useful for allocation but do not constrain logical yields:

```text
ReservationHint
  None
  CurrentSourceSize
  SourceCapacityUpperBound
  Cardinality(Exact/UpperBound)
```

Examples:

- List -> `CurrentSourceSize` is a reasonable initial allocation hint but cannot justify loop unrolling, fixed termination, or strict-zip length reasoning;
- Buffer -> current size is a heuristic, capacity is a true upper bound;
- MutMap/MutSet -> exact initial cardinality is usable for reservation, but version checks remain;
- immutable/fixed sources -> semantic cardinality directly supplies the reservation.

Optimization metadata must never turn a heuristic into a semantic fact.

## Builder consumers

### List collect

Semantic cardinality or reservation hints may inform **best-effort internal reservation**, but the optimizer must not blindly rewrite collection construction to the public `List.withCapacity(n)`.

Why:

- explicit `List.withCapacity` is governed by the List reservation policy;
- a large explicit reservation can raise `ResourceLimit`;
- the unoptimized `List()` + incremental `append` path does not cross that same explicit-reservation failure boundary up front;
- introducing a new recoverable error solely because optimization knew a size would change program behavior.

Required optimized shape:

```text
result = ordinary empty List
try internal advisory reserve(hint):
  success -> keep reserved backing
  failure/policy refusal -> continue with ordinary unreserved List
collect normally
```

The advisory reserve is compiler/VM-private unless a separately useful non-failing public API is designed. It must never turn an allocation hint into a new source-visible failure.

Upper bounds should also be capped/ignored when over-reservation would waste material memory.

### partition

Upstream `Exact(n)` can reserve at most n total slots, but independently reserving n in both outputs doubles memory. Options:

- no reservation;
- heuristic split;
- shared compiler-private builder budget.

Start conservative.

### group

Exact upstream size does not predict group cardinality. It can still bound total per-group items but does not directly justify per-list reservation.

### StringBuildRegion

Item count is not byte count. Cardinality can size chunk metadata/list lanes but exact UTF-8 bytes require separate byte-length facts.

### PersistentVector / BTree bulk collect

Exact count can pre-size mutable builder bookkeeping and benchmark expected tree shape, but should not force one giant contiguous allocation.

## Interaction with loop fusion

Fusion recomputes cardinality from the fused logical operators.

Example:

```text
Exact(100)
  map      -> Exact(100)
  filter   -> UpperBound(100)
  take(10) -> UpperBound(10)
```

Reserve 10, not 100.

## Overflow and resource limits

Cardinality arithmetic uses checked Int/host-size conversion.

Overflow degrades the fact to Unknown or triggers the same resource-limit behavior at the actual allocation boundary; do not introduce an earlier user-visible overflow error solely because optimization metadata overflowed.

## Artifact/codegen

Cardinality is compiler optimization metadata and need not become artifact semantic identity.

If serialized for AOT optimization, invalid/missing metadata must safely fall back to Unknown without changing program behavior.

## Instrumentation

Track:

- exact hints consumed;
- upper-bound hints consumed;
- reservations requested/actual;
- builder reallocations avoided;
- over-reserved unused slots;
- facts invalidated/unknown.

## Tests

Optimization on/off equivalence for:

- fixed source collect;
- map/filter/take/skip chains;
- callbacks that throw;
- mutable fail-fast source changed mid-collect;
- strict zip equal/unequal lengths;
- huge bounds/resource limits;
- arbitrary user Iter unknown fallback.

## Performance

Extend P10 or add P15:

- allocations/reallocations;
- total reserved bytes;
- ns/element;
- code size;
- over-reservation.

## Public capability threshold

Only propose a source-visible exact-size/upper-bound iteration trait when a library/API use case needs to query that information semantically.

Compiler reservation alone is not sufficient justification.
