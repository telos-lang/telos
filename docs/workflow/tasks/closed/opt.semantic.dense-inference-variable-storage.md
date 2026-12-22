---
ticket_code: T0117
---

# opt.semantic.dense-inference-variable-storage — Consolidate dense InferVarId state into indexed slots

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/checker/inference.rs`  
Recommended order: opt.semantic.inference-worklist-solver and opt.semantic.inference-provenance-local-merge establish scheduler/provenance contracts first.

## Verified source anchors

- `fresh_variable_with_support_in_frame` allocates `InferVarId` from monotonically increasing `next_var_index` and pushes metadata into `variables`.
- `InferenceSession` separately stores:
  - substitutions;
  - value substitutions;
  - lower bounds;
  - upper bounds;
  - aliases;
  - deferred terms;
  - watcher/provenance maps.
- `find_var` follows a HashMap alias chain.
- `bind` obtains metadata via `variables.iter().find(|candidate| candidate.id == rep)`.
- alias merge also searches `variables` for support/proof state.

This is dense identity with sparse/hash-based state and some O(V) metadata lookup.

## Goal

Make the variable ID itself the primary lookup coordinate.

Illustrative—not mandatory—shape:

```rust
struct VarSlot {
    frame: InferenceFrameId,
    kind: KindId,
    state: InferVarState,
    support: Option<InferenceSupport>,
    proof: Option<InferenceProofState>,

    parent: InferVarId,
    substitution: Option<TypeId>,
    value_substitution: Option<StaticValueId>,
    lower_bounds: Vec<TypeId>,
    upper_bounds: Vec<TypeId>,
    deferred_term: Option<InferenceTerm>,
    watchers: Vec<ConstraintId>,
    version: u32,

    // representation chosen with opt.semantic.inference-provenance-local-merge:
    provenance: BoundProvenanceBucket,
}
```

Start with ordinary Vec fields unless measurements justify inline-small storage.

## Union-find semantics

Current aliasing picks one representative and stores `rep1 -> rep2`. Preserve deterministic representative choice if diagnostics/support selection depends on it.

Dense parent storage enables:

- direct parent access;
- optional path compression;
- optional union-by-size/rank.

Do not introduce heuristic representative changes until tests prove semantic/diagnostic identity is insensitive to representative choice.

A conservative first migration can keep the current “rep1 becomes rep2” rule.

## Migration sequence

1. Add `slot(id)` / `slot_mut(id)` accessors while existing maps remain.
2. Replace linear metadata searches with direct indexing.
3. Move alias parent into slots.
4. Integrate opt.semantic.inference-provenance-local-merge provenance ownership.
5. Move substitutions/value substitutions.
6. Move bounds and deferred terms.
7. Move watcher storage from opt.semantic.inference-worklist-solver.
8. Remove obsolete HashMaps.
9. Replace global representative-vector allocations with direct representative iteration or dense epoch marking.
10. Only then consider path compression/union-by-size.

## Output solution compatibility

`InferenceSolution` currently exposes maps. Internal dense slots do not require changing the public solution type immediately. At finish:

- materialize maps only for solved variables that need publication;
- avoid duplicating representative substitutions internally during propagation;
- preserve existing `solved_type_for` semantics.

## Memory considerations

Dense slots can allocate empty Vec headers for every variable. Measure typical bound/watcher cardinalities. If memory grows:

- store optional Box/Arc buckets;
- share empty singleton;
- use compact enum for 0/1/many;
- only after measurement consider small-vector dependency.

## Tests

- dense ID -> exact slot mapping;
- direct metadata access;
- alias chain equivalence;
- representative merge semantics;
- solved/static value state;
- bounds on both representatives;
- deferred term merge behavior;
- support/proof merge;
- final solution publication;
- 100/1k/10k variables memory scaling.

## Closure

- no linear `variables.iter().find(id)` in hot bind/merge paths;
- no primary HashMap for state naturally indexed by InferVarId;
- `find_var` uses dense parent state;
- result/diagnostic behavior unchanged;
- memory per variable measured and non-regressing relative to removed maps.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
