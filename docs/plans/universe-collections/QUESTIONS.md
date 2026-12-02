# Open questions

Questions are ordered by implementation leverage. Resolve high-impact semantic/representation questions before low-level tuning consumes time.

## Q1 — ratify the lifetime/capture semantics of ordered evidence

The preferred architecture is now concrete:

```text
canonical trait/conformance evidence
+ frozen bilateral compare plan
+ retained immutable DispatchWorld
= stable long-lived order capability
```

Remaining questions are ratification/integration details:

- exact semantic capture-site product;
- artifact representation/validation;
- whether FrozenBilateralCapability remains VM-private;
- memory policy for old retained worlds;
- effect/callback-count guarantees for ordered collections.

See `architecture/implementation/ordered-evidence-runtime.md` and `frozen-bilateral.md`.

## Q1A — ratify the lifetime/capture semantics of Hash/key evidence

Hash-keyed collections retain cached key hashes and key classes across operations, while ordinary behavior publication can change live `hash`/equality implementations. R006 requires the runtime to preserve the canonical admitted key witness rather than combining historical buckets with incompatible latest-world callbacks.

Resolve:

- whether retained key evidence is an explicit runtime value or recovered from exact conformance metadata;
- how Hash chooses/proves its Eq versus KeyEq companion;
- how numeric SameValueZero is represented in the same evidence model;
- how Map/Set/MutMap/MutSet freeze/thaw preserves evidence lineage;
- artifact/readmission representation;
- whether publication rejects incompatible Hash changes or version-splits retained evidence worlds;
- whether Map's conditional Hash conformance retains mapped-value Hash evidence for its own lifetime.

See `architecture/implementation/hash-evidence-runtime.md`.

## Q2 — which existing heap representation should own FrozenStorage?

C02 source semantics are established, but runtime representation is still open:

1. generalize/reuse VectorObject payload helpers;
2. extend Buffer/Array freezing machinery;
3. add a distinct internal FrozenStorage object;
4. decouple heap representation from nominal class identity more generally.

The answer must preserve:

- nominal class identity;
- initialized-slot GC tracing;
- resource limits;
- copy-freeze alias safety;
- artifact/static-value behavior;
- reuse by BTree and PersistentVector.

## Q3 — conventional B-tree or B+ tree after the reference baseline?

Reference remains an ordinary B-tree.

Only revisit after measured point lookup, insertion/removal, full iteration, range scans, and persistent-version memory. Persistent leaf links are not free.

## Q4 — linear, binary, or hybrid in-node search?

Depends on fanout and real comparison activation cost. P01/P02 answer this.

Do not decide from the Python structural model alone.

## Q5 — should comparator-parameterized sorted collections exist?

A future comparator capability could support alternate orderings, but it must itself have stable long-lived semantics under behavior publication.

Do not delay canonical Ord-based BTreeMap for this.

## Q6 — can mutable freeze transfer storage ownership?

Ordinary `freeze` must preserve mutable aliases, so copy-freeze remains baseline.

A future consuming operation could transfer storage only if Telos has explicit ownership/consuming semantics or a narrowly sound invalidation contract.

## Q7 — should tiny sorted maps use flat inline representation?

Potential 0–N sorted flat representation can reduce tree/storage allocations.

Measure the crossover after the ordinary reference works. Do not complicate C03.

## Q8 — should BTree nodes carry subtree cardinalities?

Would enable rank/select and positional APIs, but increases node footprint/update traffic.

Keep out until an API/workload requires it.

## Q9 — exact public range API for sorted maps/sets

`Interval<K>` is the current draft substrate. Confirm naming/end-point semantics and make sure evaluation uses the collection's retained order evidence rather than unrelated latest-world comparisons.

Lower/upper bound methods can stabilize first.

## Q10 — should BTree degree be compile-time static internally?

Public identity must not include degree.

An internal static constant is fine; do not require unsupported symbolic `N+1` type arithmetic.

## Q11 — what helper values already disappear under product optimization?

Disassemble/profile:

- BTreeSearch;
- split/delete result variants;
- iterator path frames;
- Rope helper products;
- PersistentVector push/root products.

Extend scalar replacement only for demonstrated survivors.

## Q12 — benchmark comparator hierarchy

Keep three distinct roles:

- Telos source reference collection;
- current hash Map where developer choice is meaningful;
- Rust/host structure as labeled machine-level ceiling/reference.

Do not conflate their semantics.

## Q13 — ratify Text versus ContiguousText

Rope exposes the current abstraction leak: `Text.asSubstring` assumes one contiguous String.

Preferred split is documented under R004.

Need decisions on:

- final trait names;
- TextCursor migration;
- LineMap generalization;
- pattern/search APIs;
- reflective compatibility.

## Q14 — common indexed-sequence trait semantics

The experimental `IndexedSequence` draft intentionally leaves several questions open:

- negative-index normalization;
- error vs Option lookup as canonical requirement;
- whether `size` belongs directly or through existing `Size` capability;
- contiguous View associated type semantics;
- which existing types should conform without wrappers.

Do not force existing collection APIs into an artificial common denominator.

## Q17 — when should positional keyed collections change representation entirely?

First measure incremental numeric slot repair.

Only move to stable EntryId/chunked/order-tree representation if repairs remain dominant and large positional-edit workloads justify the added indirection/complexity.

## Q18 — Rope leaf target/coalescing policy

Initial no-coalescing source is the correctness reference.

Benchmark leaf targets (for example 1–4 KiB), retention/copy tradeoffs, concat/edit workloads before choosing an internal default.

## Q19 — naming of runtime-sized persistent vector

`PersistentVector<T>` is clear but long and can be confused conceptually with static `Vector<T,N>` by newcomers.

Keep working name until API review; do not weaken existing Vector semantics to avoid a name.

## Q20 — public versus compiler-private exact-size iteration capability

Exact-size information materially helps builders.

Start with compiler facts. Add a public capability only if user/library APIs benefit independently of optimization.
