# Implementation architecture index

This directory is the implementation-grade layer between high-level collection design and concrete source drafts.

Read it when implementing, reviewing, benchmarking, or materially changing the source skeletons.

## Core B-tree

- [type-graph.md](type-graph.md) — public/internal types, ownership graph, persistent sharing.
- [node-layout.md](node-layout.md) — 31-key baseline layout, transient overflow capacity, storage split rules.
- [invariants.md](invariants.md) — tree, ordering, persistence, builder, deletion, iterator invariants.
- [deletion.md](deletion.md) — exact borrow/merge/predecessor/successor/root-collapse algorithm.
- [iterator-range.md](iterator-range.md) — full/lower/upper/range traversal stack mechanics.
- [failure-atomicity.md](failure-atomicity.md) — callbacks, allocation and publication ordering.
- [bulk-build.md](bulk-build.md) — arbitrary and sorted construction.

## Cross-layer capabilities

- [ordered-evidence.md](ordered-evidence.md) — semantic contract for stable ordered-key evidence.
- [ordered-evidence-runtime.md](ordered-evidence-runtime.md) — exact conformance/evidence path into retained ordering.
- [frozen-bilateral.md](frozen-bilateral.md) — generalized retained bilateral-dispatch capability.
- [hash-evidence-runtime.md](hash-evidence-runtime.md) — R006 retained Hash/KeyEq evidence and cached-hash compatibility across DispatchWorld publication.
- [runtime-storage.md](runtime-storage.md) — Buffer/Vector reuse strategy and dense-storage integration.
- [compiler-lowering.md](compiler-lowering.md) — B-tree-specific application of general compiler mechanisms.
- [compiler-collection-plan.md](compiler-collection-plan.md) — exact integration into the current AST→bytecode compiler, FunctionState planning, List virtualization, proven indexes and guarded cardinality.
- [dispatch-fastpath-guards.md](dispatch-fastpath-guards.md) — reusable staged DispatchWorld exact-binding guards/materialization for ordinary sends erased by compiler fast paths.
- [performance-counters.md](performance-counters.md) — attribution counters required before C05.

## Mutable and secondary collections

- [mutation.md](mutation.md) — correctness-first mutable BTree wrapper.
- [mutable-node-specialization.md](mutable-node-specialization.md) — top-down in-place mutable representation/freeze-thaw path.
- [binary-heap.md](binary-heap.md) — heap invariants and FrozenOrder reuse.
- [deque.md](deque.md) — two-stack source baseline and ring-buffer escalation rule.
- [bitset.md](bitset.md) — 63-bit source word baseline and packed-storage rule.
- [persistent-vector.md](persistent-vector.md) — runtime-sized persistent 32-way sequence implementation.

## Existing collection improvements

- [existing-collection-performance.md](existing-collection-performance.md) — consolidated List/IndexedDict/OrderedSet/RangeMap/StringBuilder/iteration plan.
- [hash-map-performance.md](hash-map-performance.md) — Map/Set/MutMap/MutSet allocation, cursor, bulk-build and tombstone/churn optimization plan.
- [list-splice-lowering.md](list-splice-lowering.md) — compiler-private Empty/One replacement scalarization while preserving rawReplaceSlice.
- [position-index.md](position-index.md) — allocation-safe incremental position repair for IndexedDict/OrderedSet.
- [proven-indexed-access.md](proven-indexed-access.md) — alias-sensitive compiler proof for removing duplicate index normalization/bounds work.
- [mutable-bag.md](mutable-bag.md) — R005 fail-fast mutation-version alternative for MutableBag iterators.
- [mutable-sequence-iteration.md](mutable-sequence-iteration.md) — authoritative live/fail-fast distinctions and canonical sticky-exhaustion audit for mutable sequences.
- [hash-snapshot-iteration.md](hash-snapshot-iteration.md) — measured escalation path for Bag/Bijection key snapshots.
- [string-builder.md](string-builder.md) — typed StringBuilder chunks, stricter rawJoin seam, and staged string-construction-region optimization.
- [collection-rendering.md](collection-rendering.md) — snapshot/display semantics and allocation-lean List/Array rendering path.
- [range-map.md](range-map.md) — stable-order/evidence-aware interval migration for the existing AVL RangeMap.
- [iteration-cardinality.md](iteration-cardinality.md) — compiler-private exact/upper-bound iteration facts feeding builders/fusion.
- [collection-utilities.md](collection-utilities.md) — ordering/sequence/keyed algorithms, views and missing iterator adapters with evidence/callback/compiler rules.
- [performance-assistance-matrix.md](performance-assistance-matrix.md) — cross-cutting compiler/VM/runtime mechanism matrix and proof gates.

## Text structures

- [rope.md](rope.md) — pure Telos Rope representation, balancing, slicing, builder, tests/perf.
- [text-capability-migration.md](text-capability-migration.md) — proposed Text / ContiguousText split required for segmented text.

## Source quality

- [documentation-style.md](documentation-style.md) — Telosdoc/comment/complexity/invariant standard for source drafts.

## Execution map

- [source-layout.md](source-layout.md) — proposed production modules/tests.
- [edit-map.md](edit-map.md) — checkpoint-by-checkpoint repository touch map.

## Source relationship

Concrete drafts live under `../../source/`.

Architecture wins over stale draft text. Whenever an accepted decision changes a contract, update the architecture and draft together before implementation continues.

Source drafts are not normative language specifications and do not bypass the `docs/spec` ratification path for R001/R004 or other semantic changes.
