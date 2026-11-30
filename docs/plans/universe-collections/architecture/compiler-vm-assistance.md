# Compiler and VM assistance ladder

## Principle

Do not begin by asking what native collection implementation would be fastest.

Begin with correct Telos source, measure abstraction/representation cost, then remove that cost at the **lowest reusable layer**. TDR-0017's primitive-floor posture makes compiler quality part of the collection architecture: source-defined collections are expected to become fast through specialization, not by migrating policy into Rust.

## Tier 0 — source reference

Use existing language/runtime facilities.

Representative workloads:

- BTreeMap source algorithms;
- RangeMap AVL;
- BinaryHeap over List;
- two-List Deque;
- List<Int> BitSet;
- Rope AVL/source chunks;
- future PersistentVector.

Tier 0 establishes:

- semantic reference;
- callback order;
- failure behavior;
- allocation/dispatch/opcode baseline;
- structural counters.

Being slower is acceptable.

## Tier 1 — lawful devirtualization and final projection

Before adding runtime machinery, make ordinary closed source code cheap.

Targets:

- final synthesized data getters;
- internal final helper methods;
- concrete Iterate cursor construction/next;
- BTree node accessors;
- RopeNode metrics;
- List/Vector/Array primitive-backed getters;
- tiny arithmetic helpers in BinaryHeap/PersistentVector.

Rules:

- use existing dispatch-world/finality proof;
- guard ordinary overridable sends as the compiler already does;
- never bypass live behavior semantics merely because a helper is hot.

## Tier 2 — product and temporary scalar replacement

Extend existing `product_opt.rs` only where measurement shows materialization.

Targets:

- BTreeSearch;
- path frames where nonescaping;
- split/delete preparation products;
- Rope traversal/helper products;
- persistent-vector path descriptions;
- short tuple entries.

Also generalize escape analysis to **short-lived collection builders** where safe:

- empty/singleton replacement Lists around `rawReplaceSlice`;
- tiny rest/argument Lists;
- short transformation outputs that never escape.

Do not increase scalar-replacement limits globally without code-size/register-pressure evidence.

## Tier 3 — reusable dense storage

C02 introduces or generalizes:

- bounded mutable initialized-prefix storage;
- immutable runtime-sized dense storage;
- copy-freeze/range-freeze;
- generic insert/remove/shift mechanics.

Primary consumers:

- BTree nodes;
- PersistentVector nodes/tail;
- optional immutable BitSet;
- compact source indexes.

Storage mechanics contain no tree/trie/rope policy.

## Tier 4 — generic indexed-loop optimization

Collection source contains many canonical loops:

```text
let n = values.size
let mut i = 0
while i < n {
  use values.rawAt(i)
  i = i + 1
}
```

Compiler opportunities:

- hoist invariant size;
- inline/projection of size getter;
- prove `0 <= i < n`;
- eliminate repeated bounds checks;
- devirtualize raw access;
- retain a debug/assertion path during development.

This should benefit List, Array, Bytes, Vector, Slice, Buffer, BTree node search, heap sift, BitSet word loops, and Rope/PersistentVector builders.

### Proven point access

The same proof can remove duplicated normalization for one-off public lookups that already establish a canonical in-range index before `rawAt`.

Prefer native-primitive inlining/range simplification. If the native boundary remains opaque, one generic VM-private proven indexed read may cover the indexed storage families; do not add a Telos-visible unchecked selector. Mutable-length List/Buffer proofs are invalidated by possible aliased length mutation.

See `implementation/proven-indexed-access.md` and P12.

## Tier 5 — stable bilateral capability specialization

If comparison dispatch dominates:

- capture canonical proven conformance slots once;
- retain one immutable DispatchWorld;
- invoke through frozen bilateral capability;
- specialize proven candidate activation;
- preserve residual reflected lookup in the captured world;
- preserve private `unsupported()` decline behavior.

Do not substitute Rust comparator function pointers or latest-world sends.

## Tier 6 — concrete iteration specialization

Optimize source iteration without native collection loops.

### Cursor devirtualization

For known final concrete source/cursor types:

```text
source.iter
cursor.next
```

can inline/devirtualize.

### Loop lowering

Compiler may recognize the canonical iterator loop and keep cursor fields in locals/register-like slots where nonescaping.

### Iteration cardinality and builder reserve

Carry compiler-private `Exact(n)`, `UpperBound(n)`, or `Unknown` facts through standard adaptors, then pass safe exact/upper-bound counts into result builders.

Examples:

- map preserves cardinality;
- filter preserves only an upper bound;
- take/skip transform bounds mechanically;
- strict zip is exact only when successful lane lengths are proven equal.

Mutable source size is a reservation hint, not permission to remove fail-fast version checks.

See `implementation/iteration-cardinality.md` and P15.

### Fusion

Fuse compatible map/filter/take/collect chains only under callback-order and termination proofs.

## Tier 7 — List splice scalarization

Preserve the existing `rawReplaceSlice` semantic primitive while avoiding source temporaries.

Conceptual compiler/runtime lowering:

```text
replacement = Empty
replacement = One(value)
replacement = ExistingList(id)
```

Existing List source continues to express prepend/insert/remove/pop through splice.

The primitive implementation can select:

- truncate;
- remove;
- insert;
- set;
- general Vec::splice;

without adding public/native selectors.

Required equivalence tests:

- self-replacement;
- error bounds;
- allocation failure;
- negative-index source normalization;
- mutation identity;
- callback absence.

## Tier 8 — incremental positional-index repair

`IndexedDict` and `OrderedSet` can keep their public/native floor while eliminating accidental reconstruction.

Runtime helper:

`PositionIndex` updates cached slot positions after in-place Vec insert/remove/move/replace.

No key callback reruns.

Measure:

- latency by collection size/position;
- allocator activity;
- index buckets touched;
- lookup regression.

Only if this remains inadequate should representation change to stable entry IDs / chunked order storage be considered.

## Tier 9 — String construction regions

Current StringBuilder/rawJoin already gives a bulk finalization boundary.

Compiler can improve concatenation/interpolation by building one region:

1. evaluate operands in source order;
2. convert Dynamic operands exactly once;
3. retain String chunks or copy into a generic byte builder;
4. allocate/finalize one String.

StringBuilder policy remains source-visible.

Do not silently substitute Rope for String.

Potential low-level assistance must be a general string/byte construction seam consistent with the accepted String primitive floor—not a native StringBuilder algorithm.

## Tier 10 — representation specialization

Only after generic source is healthy.

Candidates:

- BTree leaf/internal physical shapes;
- BTreeSet Unit payload erasure;
- inline tiny BTreeMap;
- packed immediate primitive-key lanes;
- compact Rope leaves/branch products;
- PersistentVector leaf/internal lane distinction;
- BitSet packed word storage.

Each needs a source/reference differential mode.

## Tier 11 — static construction and materialization

For static-eligible source:

- execute collection construction at compile time;
- serialize logical/materializable value through canonical artifact machinery;
- avoid runtime builder work.

Targets:

- compiler keyword tables;
- static BTree maps;
- bit masks;
- persistent vectors;
- Rope/static generated text;
- radix tables.

Artifact serialization must encode stable semantics, not runtime ObjRefs/world-generation integers.

## Tier 12 — advanced machine-level experiments

Only after profiles justify:

- branchless in-node search;
- SIMD primitive-key comparisons;
- memmove/vectorized generic slot copies;
- cache-line node tuning;
- prefetching;
- unboxed immediate lanes.

Every experiment retains portable fallback and semantics.

## VM-private mechanisms versus primitive selectors

Not every useful lower-level optimization needs a Telos-visible primitive.

Preferred categories:

### Compiler IR / bytecode-private

- virtual List replacement lane;
- virtual short builder;
- proven bounds/range/index facts;
- generic proven-indexed read metadata/intrinsic when necessary;
- iteration cardinality facts;
- specialized frozen bilateral activation metadata;
- builder capacity hint.

### Existing primitive implementation specialization

- small List splice shapes;
- String rawJoin fast path;
- Bytes copy/fill vectorization;
- position-index repair behind existing IndexedDict/OrderedSet primitives.

### New generic native surface only when irreducible and ratified

- runtime-sized immutable dense storage if current floor cannot express safe sharing;
- bounded storage seal/range-copy if necessary.

Do not expose mechanisms merely because the compiler wants an implementation detail.

## GC and write-barrier rules

Any bulk storage optimization must preserve GC invariants:

- trace only initialized/live slots when representation has spare capacity;
- clear removed references if backing representation traces raw capacity;
- bulk moves perform required write barriers;
- no partially initialized object is published;
- frozen DispatchWorld/method handles remain traced;
- persistent shared nodes remain immutable.

## Failure atomicity

Fast paths must retain source commit points.

Examples:

- persistent collection publishes root only after all allocations/callbacks succeed;
- correctness-first mutable wrapper commits only after persistent result is complete;
- in-place mutable BTree allocates split destination before destructive movement;
- IndexedDict/OrderedSet incremental index repair must either be infallible after Vec mutation or pre-reserve any allocations first;
- String construction does not publish a partially built String after a conversion callback throws.

## Instrumentation

At minimum expose research/debug counters for:

- user comparisons/hash/equality callbacks;
- sends/invocations/cache hits;
- iterator next activations;
- allocations and bytes;
- builder materializations/elisions;
- bounds checks eliminated/retained if available;
- BTree node visits/splits/merges;
- List splice shape counts;
- position-index slots repaired;
- StringBuilder chunks/bytes;
- GC cycles/time.

Structural counters belong to debug/perf builds or tooling, not public collection API.

## Forbidden optimizations

- BTree/Rope/Trie-specific algorithm opcodes;
- moving public collection policy into Rust for speed;
- unchecked access justified by algorithm assumption alone;
- caching comparison/hash outcomes across behavior worlds without evidence;
- replacing Telos Ord/Hash/Eq with host semantics;
- silently narrowing key/value types;
- snapshotting entire collections merely to make iteration easy;
- bypassing mutation versions;
- reordering user callbacks during loop fusion/string building;
- violating Bytes zeroization/fixed-storage guarantees to reuse it as a growable builder.

## Acceptance rule for lower-layer work

A lower-level mechanism is justified when:

1. a correct source implementation/reference exists;
2. measurement identifies a mechanical/dispatch/representation cost;
3. the mechanism is reusable or is an internal specialization of an already-ratified semantic seam;
4. callback/dispatch-world/failure semantics are explicitly preserved;
5. focused benchmarks show material improvement;
6. regressions and code-size/maintenance cost are understood;
7. the primitive-floor decision process is followed when a new Telos-visible native binding is truly unavoidable.
