---
ticket_code: T0123
---

# opt.semantic.type-store-borrowed-interning — Avoid deep owned-key construction on TypeStore interner hits

Priority: **P1**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parents: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md), [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/store.rs`  
Related: `types/overlay.rs`

## Verified source behavior

`TypeStore::intern_with_kind` normalizes ConstInt, then forms:

```rust
let key = (data.clone(), kind);
```

before checking:

1. frozen prefix;
2. local `type_to_id`.

For a structural TypeData, a canonical hit can therefore pay ownership/copy cost before discovering the value already exists.

By contrast, `find_type_parameter_id` already contains a targeted optimization to avoid cloning a potentially allocating owner when the local overlay is empty. That is a useful design precedent.

## Goal

Make hit cost depend on comparing existing canonical structure, not constructing a second deep owned representation.

Conceptually:

```rust
if let Some(id) = self.find_existing_type(&data, kind) {
    return id;
}
self.insert_new_type(data, kind)
```

## Design alternatives

### A. Borrowed heterogeneous lookup

Best if the backing map can support borrowed keys with identical Eq/Hash semantics.

Challenge: local overlay uses persistent map infrastructure, so verify whether heterogeneous lookup is available without replacing that architecture.

### B. Structural hash index

Compute a hash from borrowed TypeData + kind, then lookup candidate TypeIds by hash and verify equality against arena nodes.

```text
(hash, kind) -> small candidate list
```

Collision verification is mandatory.

### C. Variant-specific canonical keys

For hot variants composed mostly of canonical child IDs, define compact keys:

- Applied: origin + static arguments;
- Union/Intersection: canonical member IDs;
- Tuple/Callable: child IDs + labels/remainders;
- Pack/family forms as measured.

This can avoid general recursive TypeData ownership on the lookup path.

## Required measurement before broad rewrite

opt.runtime.allocation-and-memory-observability should count interning by coarse TypeData variant:

- request;
- frozen hit;
- local hit;
- miss/new node;
- estimated cloned child count on hit.

Implement the least invasive design for the variants causing real copy volume.

## Frozen-prefix constraint

A frozen artifact-backed store must remain cheap:

- querying frozen data must not allocate an empty local persistent overlay;
- stable IDs remain unchanged;
- collision/index structures must be built/persisted efficiently or lazily.

## Identity invariants

- same `(TypeData, KindId)` meaning -> same TypeId;
- no duplicate canonical nodes;
- historical immutable nodes retain original denotation;
- kind remains part of identity;
- deterministic artifact identity does not depend on randomized map iteration;
- ConstInt normalization happens before lookup exactly as today.

## Tests

- repeated hit same ID;
- frozen-prefix hit;
- local-overlay hit;
- empty overlay remains unmaterialized;
- large union/tuple/static application repeated hit;
- collision handling if hash index used;
- fork/resume identity;
- canonical serialization/fingerprint unchanged.

## Closure

The common structural interner hit path must no longer deep-clone the complete TypeData merely to construct a lookup key, and any auxiliary index memory must be measured against saved allocation/copy work.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
