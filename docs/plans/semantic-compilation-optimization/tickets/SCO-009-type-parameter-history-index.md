# SCO-009 — Index historical type-parameter semantic identity

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parents: [OPT-005](../../optimization/tickets/OPT-005-compiler-incremental-query-locality.md), [OPT-006](../../optimization/tickets/OPT-006-compiler-inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/store.rs::intern_type_parameter`

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Historical global scan remains in intern_type_parameter. New execution ticket specifies overlay and collision invariants. Residual execution/qualification: [SCN-018](../../semantic-compilation-next-wave/tickets/SCN-018-historical-binder-index.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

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
