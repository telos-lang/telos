# Architectural source drafts

These files are implementation-grade source designs kept inside the planning workspace. They mirror intended production modules but are **not** currently wired into `packages/universe` or `telos-core`.

## Staged package mirror

The current full-package staging copy is [universe-modernized](universe-modernized/README.md). It preserves canonical `universe.*` paths, overlays the collection, text, and iterator drafts below, and excludes generated package caches. It remains planning source until its semantic and runtime gates close.

## Quality gates

- Every Telos draft must pass `telos dev parse` against the current grammar.
- Every Telos draft must satisfy `scripts/check-source-docs.py`: module `//!` documentation plus Telosdoc on exported declarations.
- Every Rust architecture draft must pass `rustfmt --check`.
- Drafts are not expected to semantically compile until their required C01/C02 native/semantic seams exist.
- Production placement/visibility can change when a checkpoint closes.

## Telos collection drafts

```text
source/universe/collection/
  btree_order.telos
  btree_storage.telos
  btree_map.telos
  mutable_btree_map.telos
  btree_set.telos
  binary_heap.telos
  deque.telos
  ring_buffer.telos
  disjoint_set.telos
  bitset.telos
  array.telos                // D031 direct/optional index migration
  bytes.telos                // D031 direct/optional index migration
  list.telos                 // D031 + sticky-exhaustion replacement
  buffer.telos               // sticky-exhaustion replacement
  indexed_dict.telos         // sticky-exhaustion replacement
  ordered_set.telos          // sticky-exhaustion replacement
  mutable_bag.telos          // R005 fail-fast alternative
  persistent_vector.telos
  indexed_sequence.telos
  ordered_interval_algebra.telos
```

### B-tree family

`btree_map.telos` contains concrete source algorithms for:

- binary node search;
- persistent path-copy insertion;
- overflow split propagation;
- representative-preserving duplicate replacement;
- persistent top-down deletion;
- predecessor/successor replacement;
- borrow-left / borrow-right;
- merge and root collapse;
- lower/upper bounds;
- O(height)-state in-order and interval iteration;
- Index/Collect;
- recursive structural invariant validation.

`mutable_btree_map.telos` is the correctness-first mutable peer around one persistent root plus mutation version. `btree_set.telos` reuses the exact map kernel with Unit payload.

### `binary_heap.telos`

Pure Telos max-heap over List, retaining stable ordered evidence. It isolates comparison/indexed-loop cost from tree allocation complexity.

### `deque.telos`

Pure Telos two-stack deque. This is deliberately the control baseline before any generic circular-buffer substrate is considered.

### `ring_buffer.telos`

Pure Telos bounded circular sequence over preinitialized `Buffer<Option<T>>`. It provides O(1) endpoint operations and a fail-fast logical-order iterator without adding a circular native storage type. This is the benchmark/control implementation before any lower-level ring substrate is considered.

### `disjoint_set.telos`

Pure Telos union-find over `MutMap<T, Int>` plus dense Lists. Union-by-size and path compression make it a focused consumer of hash lookup, mutation and proven-index compiler optimization rather than a new runtime primitive.

### `bitset.telos`

Compact mutable integer-domain set using existing Int bit operations and List words. The draft now also includes source-level union/intersection/difference/symmetric-difference/subset/disjoint algebra. Packed storage/popcount assistance remains measurement-driven.

### Indexed-access alignment drafts

`array.telos`, `bytes.telos`, and `list.telos` contain the D031 public wrapper migration toward the authoritative collection specs: strict direct `at` paths validate before raw access, while optional `get` normalizes negative end-relative indices and calls `rawAt` only on the proven valid branch. The internal rawAt ABI is intentionally retained for the first migration step.

`source/tests/indexed_access_migration_test.telos` captures the accepted strict-direct/optional-get distinction. Bracket-selector details remain collection-owned and are not generalized by this draft.

### Mutable/growable iterator drafts

`list.telos`, `buffer.telos`, `indexed_dict.telos`, and `ordered_set.telos` are minimal replacements that preserve current pre-exhaustion mutation behavior and add only a terminal `_done` state required by canonical sticky exhaustion.

`mutable_bag.telos` is the separate **R005 fail-fast semantic alternative** paired with heap/primitive versioning drafts. It must not be promoted while the authoritative MutableBag contract remains live iteration.

`source/experimental/mutable_bag_live_sticky.telos` is the current-spec-compatible MutableBag repair: live before exhaustion, terminal after first `None`.

### `persistent_vector.telos`

Runtime-sized persistent indexed sequence, distinct from static `Vector<T,N>`.

The source draft now includes:

- 32-way trie + <=32 tail;
- persistent append/right-spine overflow;
- indexed lookup and path-copy update;
- persistent removingLast/rightmost-leaf promotion;
- root collapse;
- recursive structure/cardinality validation;
- O(n) promoted-leaf + tail iterator;
- correctness-first `MutPersistentVector<T>` peer;
- freeze/thaw;
- fail-fast mutable iteration with semantic no-op rules.

### `indexed_sequence.telos`

API-design experiment defining read-only, mutable, and contiguous indexed-sequence capabilities without prescribing representation or inheritance.

### `ordered_interval_algebra.telos`

Internal stable-order interval algebra for future RangeMap/IntervalTree migration. It mirrors comparison-sensitive interval operations while routing every finite endpoint comparison through one retained `FrozenOrder<K>` instead of ordinary latest-world `<=>`.

## Telos text drafts

```text
source/universe/text/
  rope.telos
  string_builder.telos
```

`rope.telos` is a pure-source persistent UTF-8 AVL rope with:

- immutable String leaves;
- cached bytes/chars/height;
- height-aware persistent join;
- UTF-8 boundary-aware byte slicing;
- persistent insert/remove/replace;
- O(height)-state chunk iteration;
- explicit O(n) String flatten;
- RopeBuilder pairwise finalization;
- recursive AVL/metric invariant validation.

It intentionally does **not** conform to today's `Text`, because `Text.asSubstring -> Substring` requires one contiguous String. See `architecture/implementation/text-capability-migration.md`.

`string_builder.telos` is a typed-chunk replacement draft: it stores `List<String>` rather than `List<Dynamic>`, preserves exactly-once `toString` conversion order, retains byte capacity only as a non-observable optimization hint, and keeps one explicit contiguous-String finalization boundary.

## Experimental source

```text
source/experimental/
  mutable_btree_node.telos
  mutable_bag_live_sticky.telos
  text_traits_v2.telos
```

The C05 mutable-node experiment uses exact 31-key capacity and top-down split-before-descent rather than the persistent implementation's transient 32-key overflow builder. `text_traits_v2.telos` is the parser-valid R004 experiment separating general streaming text from contiguous Substring exposure.

## Benchmark workload source

`source/benchmarks/btree_map_workloads.telos` defines deterministic setup/work bodies for lookup, iteration, range scans, persistent updates, builds, and mutable update batches. Timing remains outside collection code and follows `docs/perf/METHODOLOGY.md`.

## Test/reference source

```text
source/tests/
  btree_map_test.telos
  btree_model.telos
  btree_model_test.telos
  btree_structure_test.telos
  essential_collections_test.telos
  indexed_access_migration_test.telos
  list_map_utility_test.telos
  mutable_bag_version_test.telos
  mutable_iterator_exhaustion_test.telos
  positional_collections_test.telos
  rope_test.telos
  persistent_vector_test.telos
  string_builder_test.telos
```

The B-tree tests combine internal invariant checking with an independent sorted-list model. Rope and PersistentVector fixtures exercise persistent historical versions and structural boundary transitions. `mutable_iterator_exhaustion_test.telos` isolates the canonical `None`-is-terminal law from each collection's separate mutation-during-active-traversal policy.

## Runtime source drafts

```text
source/telos-core/
  compiler/collection_opt.rs
  heap/dense_storage.rs
  heap/indexed_dict.rs
  heap/keyed_iter.rs
  heap/list.rs
  heap/mutable_bag.rs
  heap/ordered_set.rs
  heap/position_index.rs
  primitive/dense_storage.rs
  primitive/list.rs
  primitive/map.rs
  primitive/mutable_bag.rs
  primitive/ordered_hash.rs
  primitive/persistent_hash.rs
  primitive/persistent_keyed.rs
  primitive/persistent_order.rs
  primitive/set.rs
  primitive/string_join.rs
  vm/frozen_bilateral.rs
```

### Collection optimizer plan model

`compiler/collection_opt.rs` is the compiler-side data-model draft for per-function List virtualization, proven-index sites, rejection attribution, semantic iteration cardinality, and separate allocation-only reservation hints. It deliberately does not invent bytecode/codegen before the production encoding decision or treat live mutable source size as snapshot cardinality.

### Dense storage

`heap/dense_storage.rs` and `primitive/dense_storage.rs` specify the C02 reusable bounded/frozen storage seam. Before promotion, implementation must choose whether to generalize existing Buffer/Vector storage rather than duplicate heap machinery.

### Frozen bilateral dispatch

`vm/frozen_bilateral.rs` records the C01 runtime data shape around existing `ExecutableTraitInvocationSpec`, `RuntimeConformanceSlot`, `FrozenMethodBinding`, `ExecutableSendSite`, and `DispatchWorldCapture`. Stack/control-flow-sensitive activation remains intentionally delegated to the authoritative bilateral VM path.

### Position index

`heap/position_index.rs` is the generic incremental numeric-slot index repair helper for the existing `IndexedDict`/`OrderedSet` representation. `heap/indexed_dict.rs` and `heap/ordered_set.rs` are concrete drop-in integration drafts: positional insert/move/remove/replace mutate the entry Vec in place and repair cached numeric slots without cloning the complete Vec or rebuilding every hash bucket. The helper prepares destination buckets before logical mutation begins.

### List splice fast paths

`heap/list.rs` and `primitive/list.rs` are drop-in runtime replacement drafts preserving the single `rawReplaceSlice` semantic seam. Empty/singleton replacement Lists avoid a temporary replacement Vec and use no-op/truncate/remove/insert/set/splice-one mechanics; general multi-element/self-splice retains snapshot-before-mutation behavior. The heap draft also exposes a VM/compiler-private best-effort advisory reserve helper that silently falls back rather than introducing `List.withCapacity`'s public resource-failure boundary.

### Hash keyed collection fast paths

`primitive/ordered_hash.rs`, `persistent_hash.rs`, `persistent_keyed.rs`, `persistent_order.rs`, `map.rs`, `set.rs`, plus `heap/keyed_iter.rs`, are drop-in architecture drafts for the mechanical Map/Set performance work. They remove per-lookup bucket/collision snapshots, preserve exact-bit Map no-op updates, scan digests without a live-entry Vec, and cache persistent-order leaves during Map/Set iteration. They deliberately do **not** solve R006 by changing which Hash/KeyEq behavior is used.

### MutableBag versioning

`heap/mutable_bag.rs` and `primitive/mutable_bag.rs` are **R005 proposal** replacements adding the monotonic mutation version and canonical `rawAssertVersion` bridge while preserving the existing reentrant Hash/Eq lock. They are not production-compatible with the current authoritative live-iteration contract until R005 is ratified. `experimental/mutable_bag_live_sticky.telos` is the current-spec-compatible exhaustion-only repair.

### String raw join

`primitive/string_join.rs` is a stricter/faster `String.rawJoin` replacement draft: no temporary element snapshot, every element validated as String, checked total byte length, and one final String allocation.

## Architectural seams

`btree_order.telos` and `btree_storage.telos` intentionally look native because they represent unresolved cross-layer capabilities.

The implementation program should make each seam *smaller*, not move collection policy underneath it.

## Promotion rule

Do not copy drafts wholesale into production before their semantic/runtime owner closes:

- C01: FrozenOrder / frozen bilateral semantics;
- C02: FrozenStorage / BoundedStorage representation;
- C03: persistent BTreeMap correctness;
- C04: mutable/set/bulk integration;
- C05: measured specialization;
- Rope/Text capability migration: R004 specification ratification before Text conformance;
- PersistentVector: C02 closure plus canonical concurrent-mutation error bridge/API review;
- hash keyed devirtualization/digest caching/static prehash: R006 stable key-evidence closure first;
- MutableBag fail-fast versioning: R005 ratification; otherwise use the live sticky-exhaustion path;
- proven indexed access: D031 public indexed-access source/test migration must land first.

After a checkpoint closes, update the source draft to accepted architecture, then promote through canonical package/crate files and `docs/implementation` records.

## Verification

`scripts/validate-source-drafts.sh` parses every `.telos` draft, checks Telosdoc coverage, and rustfmt-checks every `.rs` draft. The central plan validator invokes it when the current `target/debug/telos` exists.
