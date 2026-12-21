# Implementer entry point

This is the short operational entry point for an implementation agent. Read linked architecture before editing production source.

## Before touching source

1. Confirm worktree is `const-data`; record branch/HEAD.
2. Run `scripts/capture-current-state.sh` and preserve output.
3. Run `scripts/validate-plan.sh`.
4. Run `scripts/run-source-probes.sh`; unrelated active-branch failures are blockers, not permission to repair them.
5. Inspect diffs for every source path you intend to edit. Preserve unrelated work.
6. Confirm the semantic/spec checkpoint required by your subprogram is closed.

## Lifecycle

`docs/workflow/plans/` is research/planning. Before numbered implementation, create/promote the accepted program/checkpoint under canonical `docs/implementation/` and link back here.

Do not treat parser-valid source drafts as production authorization.

## Source drafts

Read `source/README.md` first.

### C01/C02 seams

- `source/universe/collection/btree_order.telos` — source-facing FrozenOrder facade;
- `source/universe/collection/btree_storage.telos` — bounded/frozen dense storage facade;
- `source/telos-core/vm/frozen_bilateral.rs` — retained bilateral runtime shape;
- `source/telos-core/heap/dense_storage.rs` / `primitive/dense_storage.rs` — storage runtime sketches.

### B-tree program

- `btree_map.telos` — full persistent algorithm, iterators, invariant validation;
- `mutable_btree_map.telos` / `btree_set.telos` — correctness peers;
- `source/experimental/mutable_btree_node.telos` — C05 in-place representation;
- `source/tests/btree_*` — deterministic/model/reference fixtures.

### Other/new structures

- `binary_heap.telos` — stable-order heap, O(n) heapify, push/pop/replaceTop/pushPop;
- `deque.telos` — two-List source baseline;
- `bitset.telos` — compact word set plus source set algebra;
- `ring_buffer.telos` — bounded circular Buffer-backed deque/control implementation;
- `disjoint_set.telos` — source union-find over MutMap + dense Lists;
- `persistent_vector.telos` — persistent + correctness-first mutable peers, O(n) leaf cursor, freeze/thaw;
- `mutable_bag.telos` — drop-in fail-fast iterator/version replacement draft;
- `source/universe/text/rope.telos` — persistent UTF-8 Rope;
- `source/universe/text/string_builder.telos` — typed String chunk replacement draft;
- `source/experimental/text_traits_v2.telos` — R004 capability experiment;
- `indexed_sequence.telos` — indexed capability experiment.

### Existing collection performance

- `source/telos-core/compiler/collection_opt.rs` — per-function optimizer plan/rejection/cardinality data model;
- `architecture/implementation/compiler-collection-plan.md` — integration into the actual AST→bytecode compiler;
- `source/telos-core/heap/position_index.rs` — incremental IndexedDict/OrderedSet slot repair;
- `source/telos-core/heap/mutable_bag.rs` + `primitive/mutable_bag.rs` — R005 versioned MutableBag alternative drafts;
- `source/experimental/mutable_bag_live_sticky.telos` — current-spec live MutableBag with only sticky-exhaustion repair;
- `source/universe/collection/{list,buffer,indexed_dict,ordered_set}.telos` — minimal sticky-exhaustion replacement drafts;
- `source/telos-core/{heap/keyed_iter.rs,primitive/{ordered_hash,persistent_hash,persistent_keyed,persistent_order,map,set}.rs}` — Map/Set mechanical fast-path drafts;
- `architecture/implementation/hash-map-performance.md` — persistent/mutable hash-map optimization sequence;
- `architecture/implementation/hash-evidence-runtime.md` — R006 stable key-evidence gate;
- `source/telos-core/primitive/string_join.rs` — strict two-pass rawJoin replacement;
- `architecture/implementation/list-splice-lowering.md` — List compiler scalarization;
- `architecture/implementation/string-builder.md` — String construction;
- `architecture/implementation/existing-collection-performance.md` — consolidated audit implementation path.

Run `scripts/validate-source-drafts.sh` before and after draft changes.

Parser-valid means syntax only. C01/C02 source references remain semantically unavailable until canonical implementation lands.

## B-tree execution order

Do not start by copying BTreeMap into Universe.

### C00

Refresh evidence and establish runnable baseline.

### C01

Ratify and implement retained stable bilateral ordering. No local comparator hack.

### C02

Implement reusable persistent-safe runtime-sized dense storage. Decide reuse/generalization of Buffer/Vector machinery before creating redundant heap objects.

### C03

Promote persistent BTreeMap reference source and invariant/model tests.

### C04

Add mutable peer, set reuse, bulk-build/freeze-thaw.

### C05

Optimize from profiles only. Keep generic mechanisms separate from collection policy.

### C06

Integrate docs, Hypothesis strategies, central perf evidence, artifact/bootstrap checks, and polish.

## Parallel/subsequent programs

These can become their own canonical `docs/implementation` programs once dependencies close.

### Existing collection hot paths

Priority order:

1. reconcile authoritative indexed-access semantics (`analysis/indexed-access-spec-drift.md`) before proven-index lowering;
2. land canonical sticky-exhaustion fixes independently of live/fail-fast mutation policy;
3. List rawReplaceSlice empty/singleton fast paths and later compiler temporary scalarization;
4. IndexedDict/OrderedSet PositionIndex repair;
5. iterator devirtualization/cursor scalarization only after cursor semantics are aligned;
6. StringBuilder/string-build regions;
7. RangeMap stable-order migration/invariant validator;
8. Map/Set allocation-free bucket/collision scans + persistent-order leaf cursor; then measure tombstone/churn compaction;
9. snapshot-iterator work only if measured.

### Rope

Can implement pure source Rope without R004 Text conformance.

Before declaring `impl Text for Rope`, ratify Text/ContiguousText and migrate consumers.

### PersistentVector

Requires C02 storage. The source draft now has persistent append/update/pop/root-collapse, an O(n) promoted-leaf iterator, recursive validation, and a correctness-first mutable peer with freeze/thaw/fail-fast iteration. C05 may replace the mutable wrapper with exclusive mutable trie/tail storage only after preserving these semantics.

## Architectural hard stops

Escalate rather than improvise when:

- stable ordering cannot be expressed without semantic change;
- cached hash/key-class state would be queried using incompatible latest-world Hash/KeyEq behavior (R006);
- persistent storage needs a new ownership rule;
- optimization bypasses DispatchWorld/evidence compatibility;
- native primitive starts knowing about medians/splits/rotations/trie paths/rope policy;
- public collection identity would expose tuning parameters;
- a source algorithm appears to require unsupported static arithmetic;
- callback order/count would change without an explicit language rule;
- a Text/Rope API would hide flattening behind a nonallocating-view contract;
- a Bytes optimization would violate fixed-length/zeroization guarantees;
- cursor optimization would revive an iterator after it has returned `None`, or would freeze a live mutable source's current size into a snapshot-length traversal;
- indexed optimization would preserve legacy total-`at` behavior where authoritative `docs/spec` now requires a strict direct-access path.

## Source ownership

Telos owns:

- collection/tree/trie/rope algorithms;
- balancing/search/splitting;
- iteration policy;
- persistent sharing;
- user-visible mutation semantics;
- StringBuilder/RopeBuilder protocol.

Runtime/compiler may own reusable:

- storage allocation/copy/move/freeze;
- GC tracing/barriers;
- retained proven dispatch machinery;
- devirtualization/inlining;
- bounds-check proof;
- product/cursor/builder scalar replacement;
- existing primitive internal fast paths;
- cached numeric position repair.

## Most important reading

- `STATUS.md`
- `DECISIONS.md`
- `QUESTIONS.md`
- `analysis/existing-collections-audit.md`
- `architecture/implementation/README.md`
- `architecture/language-assistance.md`
- `architecture/compiler-vm-assistance.md`
- `collections/roadmap.md`
- `collections/standard-library-expansion.md`
- `source/README.md`
- active checkpoint file.

## Documentation standard

Production-bound Telos source should follow `architecture/implementation/documentation-style.md`: explain semantic contracts, complexity, invariants and non-obvious implementation choices; do not narrate syntax.
