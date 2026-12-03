# SCO-009 — Index historical type-parameter semantic identities

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parents: OPT-005 / OPT-006  
Primary source: `telos-semantic/src/types/store.rs::intern_type_parameter`  
Depends on: SCO-014; may follow SCO-008.

## Problem

Type-parameter interning must preserve a subtle but important invariant: if a declaration's binder meaning changes and later returns to a previously observed semantic meaning, the store should recover the historical `TypeParameterId` rather than minting a duplicate identity.

The current fallback can search the entire historical parameter arena to find a matching owner/index/semantics. In a long-lived LSP process with many revisions, this makes an otherwise local binder update proportional to all historical type parameters.

## Recommended index

Add a semantic-history index:

```rust
struct TypeParameterSemanticKey {
    owner: TypeParameterOwner,
    index: u32,
    semantics: TypeParameterSemanticFingerprint,
}
```

mapping to `TypeParameterId`.

The semantic fingerprint/equality must cover exactly the fields used by `same_parameter_semantics`, for example:
- name where semantically relevant;
- kind/classifier;
- variance;
- mode;
- value classifier;
- other binder semantics currently compared.

Source span/location must not be included if current behavior updates source metadata while preserving semantic identity.

## Authority

Both frozen and local historical parameters must be discoverable:

- frozen prefix may expose a sorted semantic index or be searched once when constructing the local history index;
- local insertions update the overlay index.

Avoid eagerly materializing a huge local map if a frozen store can provide efficient binary search by semantic key. Measure expected size.

## Source update behavior

Current code may update the source location for a selected local historical ID. Preserve that behavior without changing semantic key identity.

If the selected ID is frozen/immutable, source location authority should remain consistent with current semantics; do not mutate frozen storage.

## Implementation sequence

1. Define one canonical `TypeParameterSemanticKey::from_data` so key semantics cannot drift from `same_parameter_semantics`.
2. Add tests asserting key equality iff `same_parameter_semantics` for representative cases.
3. Build lookup index for new local parameters.
4. Support frozen-prefix history lookup.
5. Replace global `0..parameter_count()` fallback scan.
6. Add debug assertion that no semantically duplicate ID is inserted.
7. Remove now-dead scan code.

## Tests

- same current semantics -> current ID;
- changed semantics -> new ID;
- revert to historical semantics -> original historical ID;
- same owner/index but different variance/mode/classifier -> distinct ID;
- source-only update -> same ID;
- frozen historical binder -> recovered correctly after resume;
- 100k historical parameters synthetic lookup -> indexed lookup count constant/logarithmic.

## Counters

- history lookups;
- history hits;
- frozen index probes;
- full parameter scans (target zero);
- history-index entries/bytes if measurable.

## Acceptance

- no linear full-parameter scan in normal historical re-selection;
- exact historical identity behavior preserved;
- source metadata behavior preserved;
- resumed/canonical baseline tests remain green;
- long-session synthetic lookup scales independently of unrelated historical parameter count.

## Non-goals

- garbage-collecting historical parameter IDs;
- changing stable binder identity semantics;
- compacting all TypeStore indexes.
