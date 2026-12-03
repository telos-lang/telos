# SCO-008 — Avoid owned structural-key construction on TypeStore interner hits

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parents: OPT-005 / OPT-006  
Primary source: `telos-semantic/src/types/store.rs`  
Related: `telos-semantic/src/types/overlay.rs`

## Problem

Type interning currently forms an owned key using a clone of `TypeData` before probing frozen/local interners in hot paths such as `intern_with_kind`. For structural variants, that clone may copy boxed slices or other heap-backed payloads even when the exact canonical type already exists.

An interner hit should be cheaper than constructing another owned representation of the object being looked up.

## Goal

Provide lookup-before-owning behavior:

```rust
if let Some(id) = store.lookup_type(&data, kind) {
    return id;
}
store.insert_new_type(data, kind)
```

where the hit path avoids a deep structural clone.

## Design options

### Option A — borrowed-key lookup

If the chosen hash map supports an equivalent borrowed key/hash API, define a borrowed key view whose `Hash`/`Eq` semantics match `(TypeData, KindId)`.

This is ideal but may be awkward with `im::HashMap`.

### Option B — precomputed structural hash + collision verification

Maintain an index:

```text
(structural_hash, kind) -> one or more TypeId candidates
```

Then compare the borrowed incoming `TypeData` against existing arena nodes. Only clone/own on miss.

The hash must be deterministic for process-local lookup but need not be a stable artifact fingerprint unless reused for that purpose.

### Option C — variant-specific interners

For the hottest structural variants (application, union/intersection, tuple, callable, pack), provide constructor-specific keys composed primarily of canonical IDs and compact metadata, avoiding a recursive `TypeData` clone.

Start with measured hot variants rather than redesigning every variant at once.

## Frozen prefix

The solution must retain fast lookup against the frozen canonical prefix. Artifact-loaded frozen structures should not require allocating a local persistent map just to query them.

## Overlay behavior

`PersistentHashMapOverlay` intentionally keeps empty local maps unallocated. Preserve this property.

## Hash/identity invariants

- equality must remain semantic equality currently used by interning;
- no duplicate canonical node for the same `(TypeData, KindId)` meaning;
- returning to a previously interned meaning must return its canonical ID;
- hash collisions must be verified by full equality;
- deterministic serialized type identity must not depend on randomized iteration.

## Implementation sequence

1. Instrument interner request/hit/miss by major `TypeData` variant.
2. Count cloned child elements/bytes on current hit path if possible.
3. Prototype borrowed/hashed lookup for the top 2–3 structural variants.
4. Add duplicate-ID invariant tests.
5. Extend to additional variants only where measured.
6. Remove unconditional `data.clone()` on the common hit path.

## Tests

- repeated interning returns same ID;
- frozen-prefix hit does not create local overlay allocation;
- local-overlay hit returns same ID;
- hash collision test if a secondary hash index is used;
- large union/tuple/pack repeated intern workload;
- resumed session reselects prior canonical meaning;
- serialization/fingerprint tests unchanged.

## Acceptance

- structural interner hit path does not require cloning the complete recursive `TypeData`;
- no duplicate canonical nodes;
- frozen/local lookup semantics unchanged;
- allocation/copy counters improve on repeated structural interning fixture;
- no regression to artifact-loaded empty-overlay behavior.

## Non-goals

- changing `TypeId` width/format;
- replacing the persistent store architecture;
- broad arena compaction.
