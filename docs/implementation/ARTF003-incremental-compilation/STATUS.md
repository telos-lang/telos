---
id: ARTF003
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF003 Status

**Baseline:** `main` at `d28420746`.
**Active Slice:** Slice 6 (Query Fast-Path Refactoring).

## Checkpoint Ledger

| Slice | State | Evidence |
|---|---|---|
| S0 | COMPLETE | Baseline instrumentation added: `InvalidationReason`, `PhaseTimings`, query provider metrics, CLI `--explain` updated; `incremental.rs` 11/11 pass, cold/warm Universe verified |
| S1 | COMPLETE | `manifest.rs` authoritative `PRODUCER_INPUTS` (17 crates), `ProducerImpact` bitflags, `telos-doc` in SEMANTIC, `phalcom-native-surface` in SEMANTIC \| LOWERING, `build.rs` derived from manifest, `family_for_crate` returns `Result`; PROD-01..PROD-08 all pass |
| S2 | COMPLETE | 128-bit `QueryFingerprint`; every `Input/ProductFingerprint` finish site uses `finish128` (no 64-bit widening left in `phalcom-semantic`); `IdentityDigest`/`PortableIdentity` on declaration shells, binder headers, generic signatures, inherent body contexts; `fingerprints.rs` + `checker_dependencies` + `declaration_authority` 80/80; semantic lib tests compile (420/421, see Known failures); `telos-producer-fingerprint` 8/8; `phalcom-core --test incremental` 11/11 |
| S3 | COMPLETE | `phalcom-semantic::incremental::format`: `StableQueryKeyV1` (portable kind + stable owner key), `IncrementalQueryEvidenceV1`, `IncrementalDependencyEdgeV1`, `IncrementalQueryGraphV1` with a deterministic `TELOSIQG` v1 codec, canonical-order and decode-budget validation, and `capture_incremental_graph`. `.telos/query-graphs/<digest>` content-addressed store; `GenerationManifest` v2 `incremental_graph_digest` (v1 still decodes); `PriorBuild.incremental_graph` loaded with silent fallback. IG-01..IG-05 (semantic) 5/5; IG-04/06/07 engine test plus manifest compat 2/2; `phalcom-core --test incremental` 12/12 |
| S4 | COMPLETE | `incremental::policy::IncrementalQueryPersistence { ValueAndEvidence, EvidenceOnly, SessionOnly }` with initial table: canonical-eligible structural families keep value and evidence; `ParsedModule`, `SourceStructure`, `SourceFormalAttachment` are evidence-only; open-world, advisory, and unsupported families are session-only. Capture drops session-only nodes and any node with a session-only edge. `ParsedModule` has a graph-local module owner key, so artifact export is untouched. `s4_*` 2/2, evidence graph suite 7/7 |
| S5 | COMPLETE | `phalcom-semantic::incremental::green`: `IncrementalRevision { previous: Arc<IncrementalQueryGraphV1>, current: IncrementalGraphBuilder }`, `try_mark_green` (no prior / input changed / recursive edge validation with early cutoff, cycle edges red and recomputed), `GreenOracle` for dependency inputs and providers, `GreenResult`, `CachedValueAvailability`; cause type reuses `InvalidationReason`. `SemanticDb::{begin_incremental_revision, try_mark_green, take_incremental_revision}` respect the S4 policy. Universe warm semantic path loads `PriorBuild.incremental_graph` and publishes a captured graph. RG-01..RG-05 + cycle 6/6 |
| S6 | IN PROGRESS | Part 1: graph capture threaded out of every compiler path. Cold Universe captures from the session that builds the builtin image (`canonical_universe_incremental_graph`); packages capture inside `PackageCompilerImage` under the publishing identity scope and return it through `BuiltPackageTelosc.incremental_graph`; build closures stamp the semantic producer via `IncrementalQueryGraphV1::encode_with_producer` and `BuildRequest::producer_fingerprints`. Part 2: `CallableSignature` and `FieldSignature` decide reuse before their provider from `signature_direct_input_fingerprint` (body-free member syntax via `phalcom_ast::hash_member_signature_structure`, effective-definition flag, module `LinkedInterface`/`ResolvedImports` product fingerprints, record-key projections). `QueryMetrics::provider_executions` counts provider bodies even when their result is reused; `HierarchyEdge` decides reuse before superclass resolution from `hierarchy_edge_direct_input_fingerprint` (superclass syntax, root form, module name-resolution products) and records the resolved super's `DeclarationShell`; `DeclarationSurface` enum/data roots key on `declaration_surface_root_input_fingerprint` (range- and body-free). Gate test `s6_body_only_edit_runs_no_hierarchy_or_signature_providers` passes; `product_stability` 21/21 |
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

Fixed after S4 (incremental group 8 -> 4 failing):

- `algebraic_realization::unrelated_conformance_keeps_realization_consumer_reusable`. Two forced paths re-executed `Probe.build`. First, a structural edit seeds every prior `ConformanceDispatch(impl)` of the module as a root, and their body clients were forced. Those roots now widen the worklist only. Second, the conservative witness rebuild (every signature in a work module) retired the witnesses with the cascading `retire_query`, which wiped every client's state, and it also force-seeded those clients. Witnesses now drop only their own state (`discard_for_recompute`, same identity republished), and clients revalidate through their dependency fingerprints. `ImplLocalId` is not renumbered by appending an impl.
- `product_stability::pa8_recomputed_stable_intermediate_allows_downstream_reuse`. `callable_body_product_fingerprint` hashed `dependencies` and `semantic_dependencies`. Widening a callee parameter (`Int` to `Object`) added hierarchy evidence, so B published a new product with an identical analysis. Dependency sets are evidence: they become B's own edges and are validated there, so they no longer enter the product fingerprint.
- `product_stability::{diagnostic_aggregate_matches_cold_after_repair_and_unrelated_edit, unrelated_edit_retains_unaffected_module_diagnostics}`. The module-body pass visited every retained body and put every module into semantic and diagnostic work. Modules whose prior diagnostics had already been retained then got their body diagnostics appended again (duplicate `ReturnMismatch`), and unrelated modules showed up in `diagnostics_changed`. A module now joins work there only when its body actually recomputed. Retained body diagnostics of a module that joins work late are replaced by the final analyses instead of duplicated.

Still failing, out of ARTF003 scope:

| Test | Cause |
|---|---|
| `derived_conformance::trait_contract_edit_invalidates_derived_evidence` | Not incremental. A cold session on the edited source also reports no error: the checker does not yet enforce a trait `where Self::Element \|= Bound` clause against a blanket (derived) conformance. Incremental output matches cold. |
| `workspace_indexing::{alias_dual_relation, imported_binding, production_module_session_import_products_preserve_dual_identity}` | Source-index and editor reference indexing (lexical and semantic reference counts are 0 on a single cold update). Unrelated to incremental compilation. |
| lib `artifact::compatibility_tests::package_artifact_import_registers_trusted_receipt_in_retained_workspace_graph` | `phalcom_modules::package_project_id` mismatch. `phalcom-modules` is untouched by ARTF003. |

## S3 Closeout Notes

- IG-02 and IG-03 exposed two real portability defects, both fixed:
  - The `CallableBody` input hashed the process-local `TypeStoreId`, so two processes never agreed on it. It is removed, and the owner generic signature now hashes through `PortableIdentity`.
  - Removing a declaration or callable left stale `Ready` states for `ConstructorInitialization`, `DataDeclaration`, `EnumDeclaration`, `EnumRequirements`, `AssociatedSurface`, `StaticDefinition`, `SourceFormalAttachment`, and the callable-summary kinds. They now retire with their owner.
- Advisory (`AdvisoryModule`, `AdvisoryCallable`) evidence is excluded from the graph. It is editor lint output, and it still leaves residue after removal.
- Capture requires a `ProjectUniverse` that knows every resolved project, because stable identity panics on unknown resolved projects. The production compiler closure does not capture a graph yet: wiring real capture and consumption is S4.
- Test hygiene: the `phalcom-core --test incremental` `uic_*` tests rewrite `artifacts/universe.telosc` in place. Restore it with `git checkout -- artifacts/universe.telosc` before committing (hard invariant until S13).

## S4 Closeout Notes

- The policy is a separate classification from `canonical_query_persistence`, and the S4 test pins that `SourceStructure` and `SourceFormalAttachment` persist evidence while staying non-canonical. Artifact export code is unchanged, and IG-07 covers artifact byte neutrality.
- Still open for S5: production compiler closures (`toolchain/execute.rs`, Universe store) do not yet call `capture_incremental_graph` or set `CompiledArtifact.incremental_graph`. S5 wires capture together with consumption (`try_mark_green`).

## S5 Closeout Notes

- Open decision resolved: `GreenResult::NeedsEvaluation` reuses `InvalidationReason` (`NoPrior`, `InputChanged`, `DependencyChanged`); an edge back into a query under validation is red, so the dependency recomputes through the oracle instead of recursing.
- Open decision resolved: `try_mark_green` evaluates against the persisted previous graph. The in-session path stays `validate_reuse`. `SemanticDb::try_mark_green` takes a `StableIdentityContext` and a `GreenOracle` beyond the spec signature, since dependency inputs and providers live with the caller until S6 moves reuse checks before providers.
- T5 publication already existed from S3 (`publish_query_graph`, manifest v2 digest). The builder canonicalizes through `IncrementalQueryGraphV1::new`.
- Wiring: at S5 only the Universe warm semantic branch captured a graph; S6 part 1 closes the cold Universe and package paths.
- Not yet run on final code: full incremental suite, semantic lib suite, `phalcom-core --test incremental`.

## S6 Notes

- Every `query_*` provider in `db/query.rs` receives an already-built product, and its input fingerprint is hashed from that product (for example `callable_signature_input_fingerprint(&signature)` runs after `semantic_signature_for_member`). A reuse check before the provider therefore needs a new direct-input fingerprint scheme derived from syntax, with resolution influences carried only by recorded dependency edges.
- Decision (user): inline syntax structural hashes now; S7 replaces them with `CallableSyntaxSummary` / `FieldSyntaxSummary`.
- The signature input no longer folds in the computed signature or its diagnostics. Soundness now rests on the recorded edges (`DeclarationShell` owner, `CallableDefinition` when used, captured semantic dependencies) plus the module name-resolution environment folded into the input. A resolution influence outside those is a reuse bug; the previous scheme masked such gaps by recomputing first.
- `DeclarationShell` is unchanged: its input is the `DeclarationTypeInfo` the session builds before the query, and the "provider" only wraps it, so reuse already happens before any work.
- Graph capture records state input fingerprints, which are now the direct inputs; resumed sessions restore them from the prior image, so no seeding step is needed.
- The scheme change alters query-image input fingerprints; the committed `artifacts/universe.telosc` is stale for these families (HARD: not regenerated before S13).
- The existing `provider_invocations` counts only discard-then-publish recomputes, so it cannot see a provider that ran before a reuse hit (the old scheme passed it). The gate uses the new `provider_executions` counter instead.
- Not run on final code: full incremental suite, semantic lib suite, `phalcom-core --test incremental`. S6 table status: `HierarchyEdge`, `CallableSignature`, `FieldSignature` converted. `DeclarationSurface` class roots already validated a body-free syntax input before `register_class_surface`; only the enum/data inputs changed (they hashed source ranges and full text although the root surface depends on identity alone). `DeclarationShell` and `CallableDefinition` have no provider inside their query: the session builds `DeclarationTypeInfo` and effective definitions in its structural pass and passes the product in, already skipping definition rebuilds for modules without structural work. Converting them means gating that structural pass per declaration, which belongs with S7 summaries.
