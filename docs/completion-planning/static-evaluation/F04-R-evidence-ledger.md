# F04-R Evidence Ledger

**Program:** Static callable execution completion
**Matrix:** [F04-R-import-evidence-regression-matrix.md](F04-R-import-evidence-regression-matrix.md)
**Baseline:** `cee65719d` (`main`), working tree with F04-R test changes uncommitted
**Recorded:** 2026-10-31
**Command root** (`<scratch>` is any empty directory; keep the Universe artifact out of the tracked tree):

```bash
TELOS_TEST_FULL_TELOSC_PATH=<scratch>/universe.telosc \
TELOS_UNIVERSE_ARTIFACT=<scratch>/universe.telosc \
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo +nightly-2026-07-10 --config 'build.rustc-wrapper=""' \
  test -p telos-core --test core -- modules_package_chain --test-threads=2
```

`TELOS_UNIVERSE_ARTIFACT` must be set in the shell. `.cargo/config.toml` points it at the tracked `artifacts/universe.telosc`, and a test run whose freshness check fails rebuilds that file in place.

## Baseline (T0), before any F04-R edit

| Test | Result |
|---|---|
| `modules_package_chain::nested_static_data_survives_source_free_package_loading` | pass |
| `modules_package_chain::value_type_argument_survives_source_free_package_loading` | pass |
| `modules_package_chain::imported_static_data_survives_source_free_package_chain` | pass |
| `modules_package_chain::value_type_argument_survives_source_free_package_chain` | pass |
| `modules_package_chain::cross_project_uuid_version_singleton_reexport_has_consumer_lowering` | pass |
| `modules_package_chain::diamond_of_package_artifacts_runs_from_artifacts_in_any_dependency_order` | pass |

**Incident status (F04-STATIC-BINDING-CHAIN-01):** `imported_static_data_survives_source_free_package_chain` is **green at HEAD**. The incident note in `docs/implementation-spec/type-system-and-callables/evidence/p2-imported-constant-publication-incident.md` ("remains failing") is stale. Not copied forward as current truth: the row was rerun and passes with the authority assertions added below.

## Matrix rows

Source-free for every row: provider source is removed (`remove_package_source`) before the consumer is loaded. Cold/warm: see `F04-COLD-WARM-01`.

| Matrix ID | Topology | Prerequisite | Test | Source-free | Result | Blocking owner if red | Notes |
|---|---|---|---|---|---|---|---|
| F04-STATIC-BINDING-CHAIN-01 | A→B | — | `imported_static_data_survives_source_free_package_chain` | yes | **pass** | — | Asserts `bounds` binds to `Binding{dataprovider.data, bounds}`; consumer owns no provider module. |
| F04-VALUE-02 | A→B | — | `imported_static_data_survives_source_free_package_chain` | yes | **pass** | — | Same test; import identity asserted, runtime output kept. |
| F04-VALUE-01 | A | — | `nested_static_data_survives_source_free_package_loading` | yes | pass, **not strengthened** | — | Single-package; declaration-owner check needs metadata-bundle projection. Gap. |
| F04-TYPEARG-02 | A→B | — | `value_type_argument_survives_source_free_package_chain` | yes | **partial** | — | Asserts `corner` binding to provider `shapes.corner`. Paired type/value argument `3` is not projected by the observation. Gap. |
| F04-TYPEARG-01 | A | — | `value_type_argument_survives_source_free_package_loading` | yes | pass, **not strengthened** | — | Gap: no paired type/value assertion. |
| F04-ALIAS-01 | A→B→C | — | `f04_alias_01_reexport_keeps_lexical_binding_and_origin_owner` | yes | **pass** | — | `forwarded` (lexical) → `Binding{aliasorigin.values, original}` (canonical). Re-export does not become owner. |
| F04-EVIDENCE-01 | A→B | — | `f04_evidence_01_trait_witness_is_provider_owned_across_one_boundary` | yes | **pass** | — | Static witness and bounded-slot witness are the same provider impl. Requirement identity checked. |
| F04-EVIDENCE-02 | A→B→C | — | `f04_evidence_02_forwarded_witness_keeps_origin_owner_at_depth_three` | yes | **pass** | — | Relay `surface` never owns the witness. Consumer references the provider `measure` module directly. |
| F04-GENERIC-01 | A→B | — | `f04_generic_01_bounded_generic_call_selects_exact_provider_callable` | yes | **pass** | — | Exact `Scaler.twice(_,_)` (Class) specialization; parameter owned by `twice`; witness `scaled(_)`. Ordinary instance sends carry no portable callable (see Findings). |
| F04-ASSOC-01 | A→B→C | — | none | — | **not implemented** | artifact/type-recipe projection (executable + type-meta owners) | Normalized `Output` is not in any projected product: the concrete trait invocation carries no type bindings (`parameters=[]`). Runtime `.value` and the `<M as Measurable>::Output == Area` where-clause are compile-checked only. |
| F04-COND-01 | A→B | F03 (merged `3e586e912`) | `f04_cond_01_conditional_inherent_selection_survives_boundary` | yes | **pass** | — | Exact `Cell.doubled` (Instance), conditional impl as bound `Implementation` parameter, witness = `Doubling::twice` conformance. Consumer owns no provider impl. |
| F04-COND-02 (inapplicable) | A→B | F03 | `f04_cond_02_inapplicable_conditional_selects_nothing_on_both_paths` | yes | **pass** | — | `Int` does not conform. Artifact carries no `doubled` specialization or witness. Source-full and artifact both fail at runtime with `does not understand 'doubled'`. **Not** F03's proof-incomplete terminal case, which is not reproduced here. |
| F04-DIAMOND-01 | diamond | — | `diamond_of_package_artifacts_runs_from_artifacts_in_any_dependency_order` | yes | **pass**, strengthened | — | Authority equal across `[right,keys,left]` and `[keys,left,right]`; each dependency module appears once; loaded identity equals build-time identity. |
| F04-COLD-WARM-01 | A→B | — | `f04_cold_warm_01_rebuilt_authority_is_identical_and_load_preserves_it` | yes | **pass** | — | Two independent cold builds observe equal authority; loaded identity equals cold identity. Incremental edit parity **not** implemented (no public incremental API in this path). Gap. |
| F04-HOSTILE-01 (15.1) | A→B | — | `f04_hostile_01_missing_provider_artifact_fails_closed` | yes | **pass** | — | Fails at `package dependency is missing its exact artifact authority`. No local owner guessed. |
| F04-HOSTILE-02 (15.2) | A→B | — | `f04_hostile_02_wrong_provider_identity_fails_closed` | yes | **pass** | — | Same-named provider with another version is rejected with the same message. Also covered at artifact layer by `wrong_project_provenance_rejected`. |
| F04-HOSTILE-03 (15.3) | A→B | — | `f04_hostile_03_dangling_witness_callable_fails_closed` | yes | **RED** | executable artifact admission (`telos-core/src/modules/package_executable.rs` load path / `telos-compiler-artifact` executable validation) | Dangling witness `Conformance(impl local_id 999)` is **admitted**. Install then fails with `internal error (this is a Telos bug, please report): trait-selected callable ... has no executable method`. Fail-closed at admission is required. |
| F04-HOSTILE-04 (15.4) | A→B | — | `f04_hostile_04_wrong_conformance_owner_fails_closed` | yes | **RED** | same as HOSTILE-03 | Witness owned by the conditional inherent impl (not a conformance) is **admitted**. Same defect class. |
| F04-HOSTILE-05 (15.5) | — | — | none | — | **not implemented** | executable artifact validator | Associated output without its evidence owner. No package-level row yet. |
| F04-HOSTILE-06 (15.6) | A→B→top | — | `diamond_…` (`one artifact twice`) | yes | pass (existing) | — | Duplicate admission rejected; exact-same authority deduplicated by identity. |
| F04-HOSTILE-07 (15.7) | artifact | — | `telos-compiler-artifact/tests/hostile_matrix_test.rs::unsupported_schema_version_rejected` | n/a | pass (existing) | — | Artifact-layer coverage; not repeated at package level. |
| Artifact-layer dangling | artifact | — | `query_product_reference_must_target_an_existing_module_row` | n/a | pass (existing) | — | Query-product dangling reference is rejected at the artifact layer. The executable-witness dangling case above is **not** caught there. |

## Findings routed out of F04-R (production defects; not fixed here)

1. **Executable witness references are not validated at admission** (HOSTILE-03, HOSTILE-04). `load_package_telosc_from_bytes` accepts a conformance-slot witness whose implementation is absent or not a conformance. Doc §3 F04-F and §26 require failing before publication. Owner: executable artifact admission. Rows stay red and are not weakened.
2. **Ordinary instance sends have no portable callable identity** in the executable image. `Scaler.new().twice(...)` produced no `associated_targets`, `family_descriptors`, or `call_environments` entry. Exact selection for those sends is therefore not provable through the executable. Routed to the semantic/artifact owner. Class-side and bounded generic calls do carry exact environments and are covered by GENERIC-01.
3. **Normalized associated output is not projected** (ASSOC-01). Trait invocations carry no `type_bindings` for the concrete `Output` case. Routed to type-meta / executable owners.
4. **Tracked `artifacts/universe.telosc` is stale against embedded Universe source at HEAD.** Test runs rebuilt it in place (freshness check). Restored to HEAD for this change. Decide whether to commit a refreshed artifact. Under `TELOS_UNIVERSE_ARTIFACT_STRICT=1` (CI), a stale artifact is a hard failure.

## Gaps (not claimed as done)

- F04-VALUE-01, F04-TYPEARG-01: single-package rows not strengthened (no declaration or paired type/value projection).
- F04-TYPEARG-02: paired type/value argument not projected.
- F04-ASSOC-01: not implemented (Finding 3).
- F04-HOSTILE-05: not implemented.
- F04-COLD-WARM-01: incremental-edit parity not implemented.
- F04-COND-02: F03 proof-incomplete terminal variant not reproduced.
- Source-full vs artifact parity uses build-time authority vs load-time identity and runtime output. A projection of the in-process `SemanticSnapshot` into the same stable observation is not implemented.

## CI

`.github/workflows/artifact-source-denial-focused.yml` already runs `modules_package_chain`. The new rows live under `modules_package_chain_matrix` and `modules_package_chain_support`, so the existing substring filter includes them. No workflow edit was needed. Consequence: the focused lane is **red** until Finding 1 is fixed.
