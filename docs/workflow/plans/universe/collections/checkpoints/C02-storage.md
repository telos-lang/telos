# C02 — Reusable bounded/sealed storage

## Acceptance objective

Provide or identify a reusable storage substrate sufficient for efficient B-tree nodes without embedding B-tree policy in the runtime.

## Concrete implementation drafts

Start from:

- `../source/universe/collection/btree_storage.telos` — source-facing storage contract;
- `../source/telos-core/heap/dense_storage.rs` — immutable/mutable dense storage object draft;
- `../source/telos-core/primitive/dense_storage.rs` — primitive bridge draft;
- `../architecture/implementation/runtime-storage.md` — integration and reuse decision rules.

The Rust drafts are intentionally standalone. Before creating new `Object` variants, compare them against extending `BufferObject` and sharing immutable payload helpers with `VectorObject`. Prefer less runtime duplication when the same aliasing and class-identity semantics can be preserved.

The baseline contract is copy-freeze. Consuming/zero-copy seal is not required for C02.

## Phase A — source prototype

Prototype a node using existing facilities to establish required operations and call patterns.

Candidate prototype substrate: `Buffer<T>` for a mutable research node.

Do not publish a persistent value backed by mutable Buffer aliases.

## Phase B — API decision

Use `../architecture/storage-contract.md` to decide the smallest general abstraction.

Minimum immutable side:

- runtime size;
- indexed read;
- iteration/GC tracing;
- immutable publication.

Minimum mutable side:

- bounded capacity;
- initialized prefix;
- indexed set;
- insert/remove/shift by source loops initially;
- safe freeze.

## Phase C — runtime mechanics

If a new heap/storage kind is required:

- define allocation/resource-limit behavior;
- trace only initialized live slots;
- clear/drop removed object references correctly;
- preserve barriers on writes;
- fuzz bounds and overlapping operations;
- document copy-freeze versus consuming seal.

## Phase D — mechanical optimization

Measure source shifts/copies. Add generic bulk primitives only if material.

## Verification

- empty/full capacity edges;
- insert/remove at every position;
- reference-containing values survive GC;
- removed references are not accidentally retained if that matters to heap semantics;
- freeze cannot be mutated through old aliases;
- source and primitive bulk operations agree;
- resource-limit failures do not publish partial values.

## Exit criteria

A persistent node can own immutable contiguous key/value/child storage with runtime occupancy, and a mutable node can edit bounded storage safely.

The substrate is named/documented independently of BTreeMap.
