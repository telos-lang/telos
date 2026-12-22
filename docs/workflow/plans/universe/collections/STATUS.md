# Status

> [T0234 — Track source-first Universe collection migration](../../../tasks/open/universe.collection-modernization.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Last planning pass: 2026-11-30.

## Current state

**Phase:** implementation-grade architecture, source drafting, and evidence preparation.

**Implementation authorization:** none. Production collection/runtime implementation has not started.

**Repository:** `/Users/altunhasanli/telos-lang/.worktrees/const-data`

**Observed branch/HEAD at plan bootstrap and latest validation:** `feat/const-data` / `2a52ffec1c2d569e4a735f4a3c895e47ae472137`.

The checkout contained extensive unrelated modifications/migrations before this workspace was created. Do not reset, clean, restore, or bulk-format them.

## 2026-12-01 — Structural observation contract ratified

The P10 nominal-product syntax gate is closed. Exact-case owner slot reads,
projected overloaded variant matching, observable witness privacy and scoped
symbolic reflection are now specified. See the decision ledger above the
experimental hypotheses and matching-completion C3. These are specification
decisions, not claims of passing implementation; the COLL007 implementation
receipts remain the source of production verification status.

## Completed planning/source work

### B-tree family

- [x] parser-valid BTreeMap/MutBTreeMap/BTreeSet/MutBTreeSet source drafts;
- [x] persistent insertion, split propagation, complete top-down deletion, borrow/merge/root collapse;
- [x] stable representative semantics;
- [x] lower/upper bound and interval iteration;
- [x] O(height)-state persistent iterator;
- [x] recursive structural invariant validator;
- [x] independent sorted-list differential model;
- [x] deterministic split/delete stress fixtures;
- [x] correctness-first mutable wrapper;
- [x] parser-valid C05 exclusive mutable-node/top-down insertion experiment.

### C01 stable order / language-runtime semantics

- [x] identified DispatchWorld publication as a soundness blocker for persistent ordered topology;
- [x] traced exact evidence path from ConformanceEvidence through RuntimeConformanceSlot;
- [x] identified inherited PartialOrd `<=>` + reflected `<=>(from:)` bilateral semantics;
- [x] specified generalized FrozenBilateralCapability rather than a BTree comparator;
- [x] rustfmt-valid frozen bilateral runtime data-shape draft;
- [x] publication/GC/artifact/caller-boundary/private-decline requirements;
- [ ] formal semantic ratification of R001;
- [ ] canonical implementation.

### C02 reusable storage

- [x] audited Buffer/Vector/Array/List storage precedents;
- [x] specified FrozenStorage<T> / BoundedStorage<T> contracts;
- [x] rustfmt-valid dense-storage heap/primitive drafts;
- [x] copy-freeze/failure-atomicity/GC requirements;
- [x] proved a second major consumer via PersistentVector source design;
- [ ] decide canonical implementation reuse: extend/generalize Buffer/Vector machinery versus distinct heap representation;
- [ ] canonical implementation.

### Secondary/new source structures

- [x] parser-valid BinaryHeap source with stable-order semantics, O(n) bulk heapify, and `pushPop`;
- [x] parser-valid two-List Deque baseline;
- [x] parser-valid bounded RingBuffer over preinitialized Buffer<Option<T>>, with O(1) endpoint operations and fail-fast iteration;
- [x] parser-valid DisjointSet<T |= Hash> using MutMap + dense Lists with path compression and union-by-size;
- [x] parser-valid mutable BitSet baseline plus source union/intersection/difference/xor/subset/disjoint algebra;
- [x] parser-valid PersistentVector with append/get/update/pop/root-collapse/O(n) leaf iterator/invariant validation;
- [x] correctness-first `MutPersistentVector<T>` with freeze/thaw and fail-fast iteration;
- [x] pure-Telos parser-valid Rope with AVL join/slice/edit/chunk iteration/builder/invariant validation;
- [x] IntervalTree architecture for overlapping intervals;
- [x] compressed radix/prefix trie architecture;
- [x] experimental IndexedSequence/MutableIndexedSequence/ContiguousSequence trait draft.

### Existing collection audit/improvements

- [x] audited all `packages/universe/src/collection` families and relevant text types;
- [x] identified List temporary replacement allocations around the ratified rawReplaceSlice seam;
- [x] specified compiler-private Empty/One List splice scalarization;
- [x] identified IndexedDict/OrderedSet full Vec clone + full hash-position-index rebuild;
- [x] rustfmt-valid PositionIndex incremental-repair helper with pre-reservation/atomicity;
- [x] audited StringBuilder no-op capacity/reserve and tiny-chunk costs;
- [x] added parser-valid typed-chunk StringBuilder replacement (`List<String>`) with exact callback-order fixtures;
- [x] added rustfmt-valid `String.rawJoin` replacement removing the temporary element snapshot and validating every String;
- [x] specified compiler string-build regions and staged StringBuilder improvement;
- [x] specified RangeMap stable-order/invariant migration;
- [x] documented Bag/Bijection snapshot-iterator optimization only as measured follow-up;
- [x] specified general iteration devirtualization/fusion/builder-capacity opportunities;
- [x] audited indexed raw-access contracts across List/Array/Bytes/Vector/Slice/Buffer and specified alias-sensitive compiler-private proven indexed reads;
- [x] identified authoritative indexed-access spec drift: newer List/Array/Bytes specs require strict/direct versus optional lookup separation while current source/runtime/tests retain parts of legacy total-`at` behavior;
- [x] recorded D031 and sequenced public source/test alignment before production proven-index optimization;
- [x] added parser-valid List/Array/Bytes D031 migration drafts: strict direct `at`, optional negative-capable `get`, canonical normalized raw reads, and Array first/last type narrowing;
- [x] added focused indexed-access migration fixtures while deliberately leaving separately owned bracket-selector semantics out of this source pass;
- [x] identified MutableBag's live positional/count iteration drift risk and specified a fail-fast alternative aligned with MutMap/MutSet;
- [x] added drop-in MutableBag heap/primitive/Telos **proposal** drafts plus parser-valid versioning fixtures;
- [x] verified authoritative `MutableBag` currently specifies live iteration, so fail-fast promotion is gated by R005 rather than treated as an implementation-only fix;
- [x] verified `Buffer` explicitly requires live current-prefix iteration and must not be versioned by analogy;
- [x] identified canonical `ITER-NEXT-STICKY` violations in growable live cursors that can revive after `None` (`List`, `Buffer`, `IndexedDict`, `OrderedSet`, `MutableBag`);
- [x] added parser-valid minimal sticky-exhaustion replacement drafts preserving each collection's pre-exhaustion mutation behavior plus focused fixtures;
- [x] specified Bag/Bijection snapshot iteration as a measurement-gated generic persistent-hash cursor escalation, not immediate primitive growth;
- [x] traced Collect/Iterate/adaptor cardinality and specified compiler-private Exact/UpperBound propagation for builder reservation without a premature public ExactSizeIterate trait;
- [x] mapped collection optimization onto the actual AST→bytecode compiler architecture and added rustfmt-valid per-function plan/rejection/cardinality data-model draft;
- [x] added rustfmt-valid List rawReplaceSlice empty/singleton fast paths while preserving the single admitted splice seam and self-splice snapshot semantics;
- [x] reconciled List optimization with D031 strict direct indexing and D028 sticky exhaustion rather than regressing earlier migration drafts;
- [x] identified and drafted exact-bit identical-value persistent Map no-op upsert;
- [x] removed per-lookup mutable hash-bucket Vec snapshots in the planning runtime draft;
- [x] removed callback-only HAMT collision Vec snapshots in lookup/insert/remove preflight drafts;
- [x] removed temporary live-entry Vecs from Map/Set digest scans;
- [x] added a cached 32-slot persistent-order leaf cursor draft for Map/Set iteration;
- [x] specified persistent keyed bulk builder, callback-free conversion, tombstone/churn compaction and adaptive bulk-construction paths;
- [x] identified R006 stable Hash/KeyEq evidence lifetime as a DispatchWorld soundness gate for cached hash/key classes;
- [x] created a ranked standard Universe collection/utility expansion plan covering RingBuffer, MultiMap, identity/enum collections, DisjointSet, views and algorithm modules.

### Text abstraction

- [x] identified current `Text.asSubstring -> Substring` as a contiguous-representation constraint;
- [x] audited generic `asSubstring` consumers;
- [x] specified R004 `Text` / `ContiguousText` capability split;
- [x] kept Rope from claiming dishonest Text conformance;
- [ ] ratify R004 before production Text migration/Rope Text conformance.

### Documentation and readability

- [x] added module/type/public-operation Telosdoc to collection drafts;
- [x] documented complexity, representative, persistence, mutation and failure semantics;
- [x] added internal invariant/algorithm comments;
- [x] documented Telosdoc/comment standard;
- [x] added automated source documentation gate.

### Verification/performance planning

- [x] deterministic BTree benchmark workload source;
- [x] generated 2,592-case BTree performance matrix;
- [x] P01–P19 focused performance probes now cover frozen dispatch, fanout/sharing, mutable nodes, List splice/indexing/rendering, positional indexes, text/Rope, PersistentVector, iteration specialization/cardinality, RangeMap, MutableBag, snapshot iteration, hash-keyed lookup/collisions, persistent Map churn/order cursors, and source standard utilities;
- [x] compiler/VM assistance ladder extended across existing and new structures;
- [x] source parser, rustfmt, Markdown-link and Telosdoc validation scripts.

## Current blockers / semantic gates

### B1 — active checkout cannot currently run loose-source probes

`target/debug/telos dev run` currently fails while compiling canonical Universe with:

```text
canonical availability contract error:
canonical Universe source index failed:
native class AssociatedFamily is declared outside canonical source module
```

This is unrelated active Family work on the branch. It must **not** be repaired as part of this plan. Re-run probes after that implementation stabilizes.

### B2 — R001 stable ordering evidence requires ratification and implementation

The architecture is now specified: retain canonical proven trait/conformance evidence and the effective bilateral comparison semantics under one immutable DispatchWorld.

What remains:

- formal semantic acceptance;
- executable lowering/capture product;
- VM factorization of bilateral preference/private decline;
- FrozenOrder facade implementation;
- W1/W2 publication tests.

Production BTreeMap/Heap/RangeMap ordered topology must not use latest-world comparison as a shortcut.

### B3 — C02 storage representation must be selected and implemented canonically

The source contract and Rust alternatives are specified, but production must decide whether to:

- generalize/reuse existing BufferObject/VectorObject payload machinery; or
- introduce a distinct internal frozen-storage representation.

The choice must preserve nominal runtime class identity, GC tracing, copy-freeze alias safety, resource limits, and artifact behavior.

### B4 — R004 Text capability split requires ratification

Production Rope can exist without Text conformance, but integrating it as general Text requires separating streaming/general Text from contiguous Substring exposure.

### B5 — R006 stable Hash / key-equivalence evidence requires closure

Persistent and mutable hash collections cache canonical key hashes and retain key classes while current lookup code invokes behavior through ordinary latest-world sends. An incompatible behavior publication must not make an old typed Map/Set silently miss a key admitted under an earlier lawful witness.

The implementation must either retain canonical Hash/KeyEq evidence under a compatible DispatchWorld lineage or provide an equivalent WORLD-PROOF-STABLE publication strategy before dependent collections can observe the new world.

Mechanical allocation/cursor optimizations may proceed independently because they preserve the existing callback/evidence path. Digest caching, static prehashing and key-callback devirtualization must wait for R006.

## Next execution boundary

If implementation is authorized, first promote this research plan into canonical `docs/implementation/` records.

Then execute:

1. C00 refresh evidence against current HEAD;
2. close R001/C01 stable bilateral ordering and R006 stable key evidence using shared retained-proof machinery where possible;
3. C02 implement reusable dense storage;
4. C03 promote persistent BTreeMap source/reference tests;
5. C04 mutable/set/bulk integration;
6. C05 measured specialization and existing-collection hot-path optimizations.

Rope, PersistentVector, existing List/positional-index/StringBuilder improvements can proceed as separate implementation programs after their required shared substrate/spec gates close.

## Continuation audit — 2026-11-30, HEAD d7cde8d1

- PersistentVector core status confirmed in D021; corrected Array phase taxonomy.
- Source radix span carried through recursion; direct subscript and mutable set
  reject negative indexes, optional get still normalizes. Functional setting
  normalization remains a proposal. Validator now rejects sparse non-final
  children and redundant branch roots; fixtures cover actual second root growth.
- RingBuffer wrap arithmetic and head commit tightened; added zero-capacity,
  rejected push and active/exhausted iterator fixtures. R003 remains open.
- DisjointSet root representative and Option results specified; **admission is
  not failure-atomic in the current reference draft**. Prepared-map mutation
  plus dense reservation or staged state is required before promotion.
- PriorityQueue design exposes a shared BinaryHeap failure-atomicity blocker:
  current sift methods mutate before user comparisons. Retained priority
  comparator composition must be explicit; no PriorityQueue source yet.
- IdentityMap and dense enum collections remain gated by the source/spec
  discrepancies and missing finite-domain descriptor recorded in
  [feasibility audit](analysis/identity-and-enum-collections.md).

Validation is parser/format/documentation only; no execution, typechecking or
performance results claimed by this continuation. Production files untouched.

## Production implementation authorized — 2026-11-30

Canonical lifecycle: [COLL007](../../../../implementation/COLL007-universe-collections/PROGRAM.md). The [C1 status](../../../../implementation/COLL007-universe-collections/COLL007.C1-foundations/STATUS.md) records later production slices and focused results. The earlier compilation blockers and parser-only checks below describe their recorded revisions. R001/R006 and source nominal integration require their own acceptance evidence.
