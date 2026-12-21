# Current repository state

This document records repository facts observed during the 2026-11-30 planning pass. It is not a substitute for re-running the capture scripts before implementation.

## Relevant source ownership

### Universe collections

`packages/universe/src/collection/` currently contains:

- `array.telos`
- `bag.telos`
- `bijection.telos`
- `buffer.telos`
- `bytes.telos`
- `indexed_dict.telos`
- `interval.telos`
- `list.telos`
- `map.telos`
- `mutable_bag.telos`
- `mutable_map.telos`
- `mutable_set.telos`
- `ordered_set.telos`
- `range.telos`
- `range_map.telos`
- `set.telos`
- `slice.telos`
- `vector.telos`

### Existing sorted-tree precedent

`range_map.telos` is a persistent ordered balanced interval map implemented primarily in Telos using an internal AVL tree.

Important properties:

- source-level rotations and rebalancing already exist;
- persistent updates rebuild changed paths;
- the node representation is ordinary Telos class state;
- it proves that balanced-tree policy need not be native;
- its binary-node shape is not the desired B-tree storage model.

RangeMap is a conceptual precedent, not a base class to extend.

### Existing hash-map architecture

`Map<K |= Hash,V>` is a persistent immutable `Value` implemented through native primitives and a persistent hash-trie/order-index representation.

`MutMap<K |= Hash,V>` is an identity-bearing mutable peer with mutation versioning and fail-fast behavior.

Useful semantics to align where applicable:

- explicit generic evidence bound;
- first key representative preserved across equivalent-key replacement;
- persistent no-op updates may return the receiver;
- mutable no-op updates do not advance mutation version;
- freeze/clone concepts already exist;
- iterators have explicit runtime contracts.

BTreeMap differs in that encounter order is irrelevant: iteration order is key order.

## Storage building blocks

### `Buffer<T>`

Universe surface:

- fixed logical capacity chosen at runtime;
- mutable `Object`;
- initialized prefix;
- indexed get/set;
- push until capacity;
- slices and iteration.

Runtime `BufferObject` uses a Rust `Vec<Value>` but treats allocator capacity as an implementation detail. It reserves storage up front and exposes logical capacity independently.

**Usefulness:** very close to what a mutable B-tree node needs.

**Gap:** cannot safely serve as storage shared by persistent nodes because it remains mutable and identity-bearing.

### `Vector<T,N>`

- immutable `Value`;
- exact static extent;
- indexed reads and slices;
- explicit or contextual literal construction;
- runtime storage primitive is minimal;
- no general source-level mutable builder/seal path was observed.

**Usefulness:** demonstrates immutable contiguous sequence semantics and static extent.

**Gap:** B-tree node occupancy is runtime-varying. Current static sequence rules explicitly avoid inventing symbolic extent arithmetic to force reductions.

### `Array<T>`

- runtime-fixed extent;
- element mutation;
- mutable `Object`.

Useful as a probe substrate, not acceptable as shared persistent node storage without a freeze/ownership mechanism.

### `List<T>`

- mutable growable indexed storage;
- capacity support;
- appropriate for general user sequences, overpowered for fixed-capacity B-tree nodes.

## Compiler support relevant to source-level collections

The compiler already contains a representation-aware product optimizer in `telos-core/src/compiler/lib/product_opt.rs`.

Observed capabilities include:

- classification of non-escaping products;
- scalar replacement into frame slots;
- nested product flattening;
- a small leaf budget;
- materialization decisions;
- special handling for exact variants/Option-like values.

This means split-result records/tuples and iterator frame products should be tested against existing optimization before adding any collection-specific escape analysis.

The compiler also has guarded inlining/specialization machinery and DispatchWorld-aware runtime caches. Optimizations must integrate with those mechanisms.

## Ordering semantics

Authoritative `docs/spec/lang/traits/ordering.md` defines:

- `PartialOrd` with canonical `<=>(_) -> Ordering`;
- `Ord` as a total-order contract;
- `Ord` requires `Eq + PartialOrd`;
- `Ordering::Unordered` is illegal for lawful `Ord`;
- `<=>` is an ordinary overridable bilateral operator send.

This is sufficient for the *type* bound of BTreeMap but not by itself sufficient for long-lived tree-shape stability.

## DispatchWorld implications

`docs/spec/lang/dispatch/worlds.md` preserves live behavior publication:

- ordinary sends capture the latest world;
- exact method handles retain exact implementations;
- frozen families retain acquired arm inventory;
- live families remain live;
- proof compatibility is explicit.

A B-tree stores historical consequences of comparisons. Therefore ordering behavior is a persistent dependency, not a transient call result.

This is the most important semantic issue discovered by the plan.

## Product/data representation relevance

The 2026-11-29/30 product specifications establish:

- logical data components are immutable;
- synthesized getters are final;
- compiler may project final data components directly;
- `const data` uses the same runtime/data model;
- representation may be optimized while preserving observable semantics.

These features make small source-level helper products attractive. They do not by themselves supply variable-length immutable node storage.

## Test ecosystem

Package-local tests use `testkit` and `@test`; `packages/slotmap/tests/basic.telos` is a concrete example.

The `hypothesis` package already contains collection strategies, including Map/MutMap strategies. BTreeMap property tests should extend or reuse that infrastructure rather than inventing a standalone random harness.

## Performance infrastructure

`docs/perf/METHODOLOGY.md` is authoritative for measurement discipline.

The repository already has:

- `docs/perf/probes`
- `docs/perf/runs`
- `benchmarks/`
- `target/debug/telos-perf` (at inspection time)

This planning workspace may keep experiment-specific scripts/results locally, but accepted benchmark runs should ultimately follow the central performance workspace conventions.

## Current executable-probe blocker

A minimal `target/debug/telos dev run` invocation failed before executing user source because current active Family changes cause canonical Universe source indexing to reject `AssociatedFamily` placement.

The error is retained under `../../../../logs/planning/universe/collections/evidence/dev-run-blocker.txt`.

Do not “fix” that from this program.
