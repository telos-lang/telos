# 2026-11-30 — collection audit, Telosdoc, and performance-assistance expansion

## Scope

Continued the implementation-grade planning workspace after the B-tree core was specified.

Objectives:

- apply production-quality Telosdoc/comments to source drafts;
- audit every existing Universe collection/text structure for semantic/performance opportunities;
- add additional source-first structures where they fill a real gap;
- make remaining compiler/VM assistance reusable and proof-backed;
- preserve the accepted primitive-floor architecture.

## Documentation work

Added/expanded Telosdoc for:

- BTreeMap / MutBTreeMap;
- BTreeSet / MutBTreeSet;
- BinaryHeap;
- Deque;
- BitSet;
- FrozenOrder;
- FrozenStorage / BoundedStorage;
- Rope / RopeBuilder / RopeChunkIter;
- PersistentVector;
- indexed-sequence and Text capability experiments.

Added `architecture/implementation/documentation-style.md` and `scripts/check-source-docs.py`.

The source validator now requires:

- module `//!` documentation;
- Telosdoc on exported declarations;
- parser validity;
- rustfmt validity for Rust architecture drafts.

## Existing collection audit findings

### List

Public mutation correctly derives from one `rawReplaceSlice` floor primitive, but empty/one replacement Lists are avoidable temporaries.

Plan: compiler-private virtual Empty/One replacement lane plus fast paths inside existing primitive; no new mutation selectors.

### IndexedDict / OrderedSet

Many positional operations clone the entire entries Vec and rebuild the full hash->positions index.

Plan: mutate Vec in place and repair cached numeric slots incrementally. `PositionIndex` Rust draft now includes pre-reservation so repair is infallible after commit.

### Indexed reads

List/Array/Bytes/Vector/Slice/Buffer often prove/normalize indexes in Telos and repeat normalization/bounds work in raw primitives.

Plan: compiler-private alias-sensitive ProvenIndex fact; prefer primitive inlining, fall back to one generic VM-private proven indexed read if needed. No unchecked source API.

### MutableBag

Found a semantic iterator gap: live positional/count iteration has no mutation version, unlike MutMap/MutSet.

Plan: monotonic version, fail-fast value/entries iterators, exhausted-iterator law, no invalidation on semantic no-op.

### Bag / Bijection

Key snapshots allocate Arrays but preserve a clean callback-free native/source boundary.

Plan: measure first. Only if material, add one generic persistent-hash/order traversal cursor; no type-specific rawNext selectors.

### RangeMap

Persistent AVL topology currently uses live comparison not only in node search but throughout Interval algebra.

Plan: C01 FrozenOrder + internal evidence-aware OrderedIntervalAlgebra, then thread it through every comparison-sensitive RangeMap operation. Ordinary Interval remains live.

### StringBuilder

Capacity/reserve are currently ineffective and tiny append chunks can be expensive.

Plan: preserve source StringBuilder and rawJoin; prefer compiler StringBuildRegion and virtual chunk builder; only consider a generic growable String construction buffer after measurement.

### Array / Vector / Slice / Buffer / Bytes

Primary common opportunity is indexed proof/inlining and capability-level API reuse. Do not collapse their distinct mutability/extent/security semantics.

## Added source structures

### Rope

Pure Telos AVL Rope:

- immutable String leaves;
- cached byte/char counts;
- height-aware join;
- UTF-8-safe slicing and edits;
- chunk iterator;
- RopeBuilder;
- recursive invariant validation;
- exact no-op identity for zero-length remove/empty replace.

Rope intentionally does not implement current Text because `asSubstring` requires contiguous storage.

### PersistentVector

Runtime-sized persistent 32-way trie + <=32 tail:

- append;
- get/update;
- removingLast;
- root growth/collapse;
- structural validation;
- reference indexed iterator.

Validates C02 dense storage beyond B-tree use.

### OrderedIntervalAlgebra

Parser-valid stable-evidence interval helper for future RangeMap/IntervalTree migration.

### Indexed sequence traits

Experimental capability surface for shared generic algorithms without inheritance.

### Text capability experiment

Parser-valid general-versus-contiguous Text split (R004).

## Compiler/VM mechanisms added

- frozen bilateral retained dispatch;
- reusable dense storage;
- final property projection/inlining;
- product/cursor/builder scalar replacement;
- proven indexed access;
- compiler-private iteration cardinality;
- exact/upper-bound builder reservation;
- Iterate devirtualization/fusion;
- List splice temporary scalarization;
- incremental positional index repair;
- StringBuildRegion;
- static collection evaluation;
- representation specializations only after source/reference evidence.

## New performance probes

P05–P15 now cover:

- List splice scalarization;
- positional index repair;
- StringBuilder/Rope flatten;
- Rope persistence;
- PersistentVector;
- Iterate specialization/fusion;
- RangeMap stable ordering;
- proven indexed access;
- MutableBag versioning;
- hash snapshot iteration;
- iteration cardinality/reservation.

## Architectural corrections

1. Rope is a text structure, not a generic collection.
2. Text's current `asSubstring` makes contiguity part of the protocol; a segmented Rope requires a capability split.
3. MutableBag's issue is semantic, not just performance.
4. RangeMap needs evidence-aware Interval algebra, not a few local FrozenOrder substitutions.
5. Array/List/Bytes raw absence behavior is safe; duplicate index work is an optimization issue, not an Array correctness bug.
6. Compiler/VM-private specialization is distinct from growing the Telos-visible primitive floor.

## Production boundary

No production package/compiler/runtime files were changed in this pass.

All implementation-grade material remains under `docs/workflow/plans/universe/collections/` pending canonical `docs/implementation/` promotion and required semantic ratification.
