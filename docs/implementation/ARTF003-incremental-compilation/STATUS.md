---
id: ARTF003
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF003 Status

**Baseline:** `main` at `d28420746`.
**Active Slice:** Slice 3 (Incremental Evidence Graph Format).

## Checkpoint Ledger

| Slice | State | Evidence |
|---|---|---|
| S0 | COMPLETE | Baseline instrumentation added: `InvalidationReason`, `PhaseTimings`, query provider metrics, CLI `--explain` updated; `incremental.rs` 11/11 pass, cold/warm Universe verified |
| S1 | COMPLETE | `manifest.rs` authoritative `PRODUCER_INPUTS` (17 crates), `ProducerImpact` bitflags, `telos-doc` in SEMANTIC, `phalcom-native-surface` in SEMANTIC \| LOWERING, `build.rs` derived from manifest, `family_for_crate` returns `Result`; PROD-01..PROD-08 all pass |
| S2 | COMPLETE | 128-bit `QueryFingerprint`; every `Input/ProductFingerprint` finish site uses `finish128` (no 64-bit widening left in `phalcom-semantic`); `IdentityDigest`/`PortableIdentity` on declaration shells, binder headers, generic signatures, inherent body contexts; `fingerprints.rs` + `checker_dependencies` + `declaration_authority` 80/80; semantic lib tests compile (420/421, see Known failures); `telos-producer-fingerprint` 8/8; `phalcom-core --test incremental` 11/11 |
| S3 | PENDING | — |
| S4 | PENDING | — |
| S5 | PENDING | — |
| S6 | PENDING | — |
| S7 | PENDING | — |
| S8 | PENDING | — |
| S9 | PENDING | — |
| S10 | PENDING | — |
| S11 | PENDING | — |
| S12 | PENDING | — |
| S13 | PENDING | — |

## S2 Closeout Notes

- The "39 semantic incremental failures caused by S2" claim was wrong: clean `main` at `d28420746` fails the identical 39 tests. They were pre-existing.
- Fixed in this pass (39 -> 8 failing, 298 passing):
  - `revalidate_downstream_callable_body` demoted callables already `Recomputed` this revision to `Reused` (stats and dispositions under-reported).
  - Pass-1 bodies (no module value environment) and the module-body pass (with it) overwrote each other's `CallableBody` input fingerprint every revision, so no body was ever reused. A provisional request now reuses the refined module-environment product when it is reusable.
  - The inferred-return refresh seeded every recomputed inferred-return callable, even with an unchanged published contract. It now seeds only new or changed contracts (withheld SCC members included).
  - `update_callable_body_product` now marks a key recomputed only when its product changed. A changed refresh product clears the stored input fingerprint so the module-body pass cannot reuse a product analyzed without module values.
  - Stale guard tests updated (`FieldSignatureProduct`, metadata reads now require a known declaration). The proof-predicate origin probe now uses `CheckingContext::resolve_type_name_with_path`.
- Out of S2 scope, recorded for S9: `CallableBody` input still hashes the process-local `TypeStore::id()`. That is harmless while `CallableBody` is `OpenWorld` (not persisted), but it must go before body evidence is persisted.

## Known failures (pre-existing, not S2)

| Test | Cause |
|---|---|
| `algebraic_realization::unrelated_conformance_keeps_realization_consumer_reusable` | Previously masked by the disposition-demotion bug. A structural edit seeds every previous `ConformanceDispatch(impl)` of the module as a root, and their body dependents are force-recomputed with no fingerprint early-cutoff. Belongs to S5/S8 (`try_mark_green`, explicit buckets). |
| `derived_conformance::trait_contract_edit_invalidates_derived_evidence` | Trait contract edit does not invalidate derived evidence. |
| `product_stability::pa8_recomputed_stable_intermediate_allows_downstream_reuse` | Republished product fingerprint differs. |
| `product_stability::{diagnostic_aggregate_matches_cold_after_repair_and_unrelated_edit, unrelated_edit_retains_unaffected_module_diagnostics}` | Diagnostic aggregate drift. |
| `workspace_indexing::{alias_dual_relation, imported_binding, production_module_session_import_products_preserve_dual_identity}` | Source-index and editor reference indexing; unrelated to incremental compilation. |
| lib `artifact::compatibility_tests::package_artifact_import_registers_trusted_receipt_in_retained_workspace_graph` | `phalcom_modules::package_project_id` mismatch; `phalcom-modules` is untouched by ARTF003. |
