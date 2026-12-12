# 09 · Index semantic owners during portable query validation

**Priority P1 for every fresh process.** The [pinned warm Ecom release trace](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) reports 114.07 ms validating Universe query structural fingerprints within a 943.61 ms toolchain load. The [cold trace](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) reports 114.35 ms. Row lookup is a confirmed scaling problem inside this stage. Hashing and serialization share the same timer.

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

Measure cold Universe load and full one-shot checks with the same isolated toolchain, then package import and export separately. Report a no-index control and an observer-off release comparison. If hashing dominates, retain only demonstrably useful family indexes. Measure once per unique decode after [05](05-decode-each-dependency-once-per-command.md).

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.
