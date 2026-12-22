---
ticket_code: T0124
---

# opt.semantic.type-parameter-history-index — Index historical type-parameter semantic identity

Priority: **P1**  
State: **CLOSED / FOCUSED_TESTED (feat/const-data; Rank 2)**\
Parents: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md), [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/store.rs::intern_type_parameter`

## Current source reconciliation — 2026-12-06

Rank 2 implemented the shared semantic projection, frozen sorted prefix index and persistent local overlay; `intern_type_parameter` no longer scans the full parameter arena. The focused store suite passed 14/14 tests, including historical re-selection and value-classifier identity. See [Rank 2 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-02-opt.semantic.historical-binder-index.md) and [opt.semantic.historical-binder-index](opt.semantic.historical-binder-index.md). The sections below preserve the pre-implementation defect analysis.

## Verified source behavior

`intern_type_parameter` must preserve historical binder identity:

1. current owner/index lookup;
2. if semantic fields match, reuse current ID;
3. otherwise scan all historical parameters:
   ```rust
   (0..self.parameter_count() as u32)
       .map(TypeParameterId)
       .find(...)
   ```
4. if an old semantic meaning matches, reselect it;
5. otherwise allocate new immutable history.

This behavior is intentional and tested. The cost model is the problem.

## Semantic key

Create one canonical key that exactly matches `same_parameter_semantics` plus owner/index:

```rust
struct TypeParameterSemanticKey {
    owner: TypeParameterOwner,
    index: u32,
    semantic: TypeParameterSemanticFingerprint,
}
```

Do not hand-maintain two independent definitions. Refactor `same_parameter_semantics` to compare the same canonical semantic projection used by the key.

Potential fields include kind, variance, mode, classifier/value-classifier and any other current semantic field. Verify exact struct at implementation time.

Source span/location must remain excluded if source-only changes currently preserve ID.

## Index ownership

Need lookup across:

- frozen prefix history;
- local overlay history.

Options:

### Frozen sorted index
Build/encode a sorted semantic-key -> TypeParameterId index.

### Local overlay index
Persistent/local map for parameters added after fork.

### Lazy composite index
Build a process-local index on first historical lookup from frozen/local arenas, then update incrementally.

Choose based on artifact size and lookup frequency.

## Current-key index compatibility

Keep `parameter_to_id` semantics for “current owner/index meaning” separate from semantic-history lookup if necessary. The two questions differ:

- what binder is current for this owner/index?
- has this exact meaning ever existed?

## Source metadata update

Current code can update source information on selected local history entries. Preserve that behavior. Frozen history is immutable.

## Tests

- same current meaning -> same ID;
- changed meaning -> new ID;
- revert -> exact original ID;
- repeated toggling does not mint duplicates;
- source-only movement -> same ID;
- frozen-resume history selection;
- same owner/index but differing semantic field -> distinct ID;
- 100k unrelated historical parameters do not increase semantic-history lookup work.

## Metrics

- semantic-history lookups/hits;
- frozen/local index probes;
- full arena scan entries examined;
- index entries/bytes.

## Closure

Normal historical re-selection performs no linear `0..parameter_count()` scan, while all current resume/binder identity tests remain unchanged.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
