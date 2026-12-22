> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 09 · Index semantic owners during portable query validation

Canonical owner [T0200](../../../../../../tasks/open/opt.artifact.portable-structural-evidence-index.md). The dated plan below records the original investigation. The owner tracks current implementation and remaining acceptance.

**Priority P1 for every fresh process.** The [pinned warm Ecom release trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) reports 114.07 ms validating Universe query structural fingerprints within a 943.61 ms toolchain load. The [cold trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) reports 114.35 ms. Row lookup is a confirmed scaling problem inside this stage. Hashing and serialization share the same timer.

## Evidence

`telos-core/src/modules/canonical_artifact.rs::load_universe_telosc_from_bytes_with_timings_and_budget` validates structural evidence before semantic import. Package wire decode does the same in `telosc_compiler_wire.rs`. The writer in `telos-semantic/src/artifact/export.rs` refreshes these fingerprints too.

`telos-compiler-artifact/src/query.rs::validate_portable_structural_fingerprints_v4` walks roots and dependency evidence. Roots already have row indices. For each eligible dependency, `dependency_owner_module_is_local_v4` may search twelve row collections. A local key then scans its family to find the owner and prove uniqueness. With unique callable signatures, the second iterator advance must exhaust the remaining rows. With E local contract dependencies and R signatures this alone performs E × R owner checks. Nominal and alias shell lookup searches both collections. The refresh path shares the same helpers.

## Architecture

1. Add a short-lived view borrowing one immutable SemanticWorld. Build a module membership set from precisely the union in the locality predicate and an owner-to-row table for each demanded structural family. Use full stable project and module paths. Prefer sorted borrowed references and indices with binary search for predictable bounded storage. Benchmark direct scans for tiny inputs.
2. Preserve zero, one and ambiguous outcomes. Combine nominal shells and aliases for ambiguity checks. Keep exact callable side, arm, owner and nested signature identity. Preserve named and subscript selector matching. A malformed row must match exactly when the old predicate would match. Record ambiguity without reporting it until that evidence item is visited. Unreferenced duplicates must retain the existing validation behavior.
3. Route batch validate and refresh through this view. Retain indexed root checks and the original digest functions, product families, legacy native encoding, domain bytes and exclusions for body-derived fields. Keep aggregate owner checks and foreign-owner deferral in original order. Preserve the single-item APIs as the oracle. In `telos-semantic/src/artifact/query_product_import.rs` use the same view only where that separate importer performs a batch against exactly the same immutable world.
4. Thread existing allocation budgets through the loader's batch entry points. Use bounded temporary scratch and charge it under the loader contract. If scratch would alter a formerly admissible budget, fall back to the original scan without consuming that budget. Do not keep an index in the published snapshot or introduce a wire format change. Index lookup must never substitute for hash verification.

## Measurements and tests

Count owner comparisons, locality row visits, rows indexed, digest bytes and time separately for membership, row selection and hashing. Scale matched unique rows and evidence from 64 to 4,096. Require construction plus lookups bounded by O((R + E) log R) for each indexed family, plus actual key and hash byte costs. Use `query_portable_fingerprint_test.rs`, `query_allocation_test.rs` and semantic artifact compatibility fixtures. Compare every refreshed byte and exact first error for missing, ambiguous, foreign, cross-family collision, wrong aggregate, forged row, changed typed arm and low-budget inputs.

Measure cold Universe load and full one-shot checks with the same isolated toolchain, then package import and export separately. Report a no-index control and an observer-off release comparison. If hashing dominates, retain only demonstrably useful family indexes. Measure once per unique decode after [05](../../../../../../plans/optimization/compiler/incremental/05-decode-each-dependency-once-per-command.md).

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Keep the wire format and fingerprint algorithms unchanged. This ticket adds a temporary lookup view over one immutable `SemanticWorldV4`.

### Files and symbols

- `telos-compiler-artifact/src/query.rs`
  - `QueryImageV4::validate_portable_structural_fingerprints_v4`
  - V4 portable structural fingerprint helpers
- `telos-semantic/src/artifact/export.rs`
  - V4 fingerprint refresh path
- `telos-semantic/src/artifact/query_product_import.rs`
  - only batch callers over the same immutable world
- tests:
  - `query_portable_fingerprint_test.rs`
  - `query_allocation_test.rs`
  - semantic artifact compatibility tests

### 1. Introduce a borrowed validation view

Add a private type:

```rust
struct PortableStructuralIndexV4<'a> {
    world: &'a SemanticWorldV4,
    local_modules: Vec<&'a StableModuleRef>,
    // one sorted owner/row table per demanded structural family
}
```

Use the exact stable owner types already present in `query.rs`. Each family table stores borrowed owner identity plus row ordinal/reference; it must not clone the semantic rows.

### 2. Preserve zero/one/ambiguous outcomes

Use an explicit lookup result:

```rust
enum OwnerLookup<T> {
    Missing,
    Unique(T),
    Ambiguous,
}
```

Sort by full stable owner identity and original row ordinal.

Where the existing predicate searches multiple families together, construct a combined ambiguity view. Do not let an index silently choose the first row if the scan path would reject ambiguity.

Callable keys must retain side, arm/local ordinal, selector kind and nested owner identity; a name-only index is invalid.

### 3. Build locality once

Replace repeated `dependency_owner_module_is_local_v4` row-union scans with one sorted unique module set built from exactly the same structural families.

A module mentioned only by an unrelated row family remains foreign if the old predicate would have treated it as foreign.

### 4. Route batch validation through the view

Add an internal batch entry:

```rust
fn validate_portable_structural_fingerprints_v4_with_index(
    &self,
    world: &SemanticWorldV4,
    index: &PortableStructuralIndexV4<'_>,
) -> Result<(), ArtifactError>
```

The public validator constructs the view only when bounded scratch is available. Keep the original scan implementation as a test oracle and budget fallback.

### 5. Share the view with refresh

The export refresh path should construct one view and reuse it for every structural evidence item while retaining the exact existing digest functions and output ordering.

Do not persist the index in `SemanticWorldV4`, an imported snapshot or an artifact.

### 6. Preserve allocation behavior

Charge temporary vector/index storage under the loader/export allocation budget.

If index construction would make an input fail that succeeds on the scan path, fall back from a pristine child budget before changing caller-visible charge. Indexing cannot become a new minimum-memory requirement.

### 7. Error-order and scale tests

Compare indexed and scan paths for missing owner, ambiguous owner, nominal/alias collision, foreign owner, wrong aggregate, forged row, wrong callable arm, late unreferenced duplicate and one-byte-short budget.

Assert exact first error and exact refreshed/encoded bytes.

Measure owner comparisons, locality visits and hash bytes separately from total validation time. The optimization is successful when owner selection scales with the indexed representation while digest work remains identical.
