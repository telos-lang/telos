# ACQ-020 — Exact portable artifact admission attribution

Date: 2026-12-08. Branch `feat/const-data`, base `89fa9338f45d5be29527602568db8453853e3abb`, dirty source. T0050. Raw evidence: [attribution and transport reuse](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-020-attribution-20261208-071824/). Debug attribution candidate SHA-256 `8963c6a31359dd66fbb0ca47962a766439ff5fba45f1eb3afec4e8ebfea4a54f`, same preserved Universe file SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. No release comparison.

## Implementation and authority

- `admit_package_set_with_target` now records each set, actual compiler-wire decode, authenticated header digest, input/admission order, publishing digest, exact stable/native project claims (including framework receipt designation), Universe and limits. `compose_artifact_semantic_base_impl` records actual semantic-stage order, preceding artifact digest sequence, receiving store cardinalities and allocation-ledger remaining before/after. Universe section-validation parent records its authenticated digest and limits. Callable-analysis import records callable and expression counts and budget deltas. All formatted tags are detailed/trace only; feature-off compiles out these changes.
- `scripts/analyze_artifact_admission_attribution.py --check <raw reports>` verifies successful imports have owners and record counts, reports ancestry, and groups candidates by portable prefix and full recorded context. Header digests authenticate header, directory and sections, not necessarily every padding byte; no new full-buffer rehash was added. Raw-byte provenance and independently proven native lineage/producer equality are still required for a cross-transaction cache. Cardinality equality is not lineage proof. Remaining budget differs between sets. No reuse is authorized by a telemetry tag.
- Prior T0050 borrowed-byte and typed-prior receipt slices already exist. Do not duplicate T0104. `prefix_without_project` retains final stores and filters generations; its result is not a general canonical prefix certificate. `ArtifactIdentityScope` supplies an ambient publishing override and entire project catalog. Executable validation considers other executable images and admitted conformance owners in the set. Same portable prefix does not imply same full executable validation authority.

## Exact Ecom no-op trace

All nine callable-analysis imports now have an owner; 919.901 ms total, inside the 5020.702 ms fresh-process detailed debug wall sample. Four nonoverlapping set spans total 2475.638 ms; eight package-stage spans total 1415.125 ms; eight compiler-wire decode spans total 378.411 ms. Nested phases are not additive. Universe import is separate.

| Set ID | Publishing target | Actual composition order | Inclusive ms |
|---|---|---|---:|
| 68 | testkit | testkit | 223.43 |
| 91 | hypothesis | testkit, hypothesis | 558.51 |
| 134 | measure | measure | 272.83 |
| 158 | ecom | measure, testkit, hypothesis, ecom | 1420.86 |

| Artifact | Wire decodes | Decode ms | Semantic stages | Stage ms | Callable imports | Import ms |
|---|---:|---:|---:|---:|---:|---:|
| Universe | separate | — | separate | — | 1 | 345.900 |
| testkit | 3 | 75.848 | 3 | 299.414 | 3 | 118.934 |
| hypothesis | 2 | 125.757 | 2 | 453.345 | 2 | 191.504 |
| measure | 2 | 82.561 | 2 | 301.975 | 2 | 109.763 |
| ecom | 1 | 94.245 | 1 | 360.392 | 1 | 153.800 |

Same artifact and ordered preceding package sequence plus Universe, limits and receiving counts match for testkit 68→91 and measure 134→158 only. Later import times 40.291 + 56.338 = 96.629 ms; corresponding stage times 94.900 + 153.449 = 248.349 ms (candidate cost, **not** proven avoidable). No repeated full recorded context: publishing override and entire authority catalog differ. Cumulative composition budget differs: Testkit before stage 1,052,770,749 vs 1,015,300,550 bytes; Measure 1,042,356,163 vs 937,372,286. These are allocation ledger values, not RSS.

Testkit receives 5954 types/13 static values alone or before Hypothesis, but 6234/368 in Ecom. Hypothesis receives 6322/13 in its independent set and 6602/368 in Ecom. This rules out the naive reuse of their relocated products based solely on digest or stable project ID. A different valid topological ordering might improve reuse but cannot be adopted without relocation, canonical output, negative authority and dependency visibility qualification. Do not reorder just to force a cache hit.

## Validation

Attribution build 42.02 s. All four Ecom state scenarios pass (wall ms 37736.750, 5020.702, 17289.775, 4989.478). Body recomputations 1181/0/689/0, one historical restoration after revert. New analyzer passes all four raw traces. Existing graph and callable-body check analyzers pass D0-build and private edit; the latter correctly reports missing initial-body spans if invoked on exact-hit reports, which were excluded from its applicable strict workload set. The first analyzer invocation accidentally included matrix.json, which has no spans; rerun passed the four actual reports. Retain both errors as non-compiler tooling/invocation evidence. No speedup claim for instrumentation-only candidate.

## Decision and next steps

1. Defer command-scoped relocated-prefix reuse pending exact catalog/override equivalence and native store prefix proof. Same prefix can at most suggest two candidates in this trace, not explain the majority of 919.9 ms import time.
2. ACQ-021 removes an independently proven same-transaction duplicate container parse; no cross-call receipt or weaker semantic/executable validation. Keep T0050 open.
3. Highest next localized investigation: break the callable-analysis import into bindings, expression facts/status, dispatch/evidence, specialization, denotations, expression assembly, flow/type environment and final publication; aggregate time and element counts per family using existing detailed instrumentation. Measure Universe separately. `import_callable_observed_import_phases` repeatedly resolves stable module/source-import ordinal; `source_import_binding_at` scans module and import rows, but do not optimize until measured. Also quantify metadata/test-entry duplicate decoding, query reader prefix validation, executable proof snapshot composition and final query catalogue pairwise scans. Separate mandatory validation from optional materialization; do not activate T0134 on these timings alone.
4. ACQ-002 Phase B, Q3 edited locality, producer-bound intrinsic receipt, embedded/source-denied gates and matched observer-off release qualification remain open.

## Focused regression results (2026-12-08)

- `modules::telosc_compiler_wire::staging_transaction_tests`: 3 passed; initial incorrect filter matched zero tests, retained in `transport-unit-tests.log`, corrected exact module filter result in `transport-unit-tests-corrected.log`.
- `modules_package_chain::borrowed_transport_rejects_mutation_and_stricter_limits`: 1 passed (5.44 s), same-length metadata corruption, stricter artifact limit, successful retry, source removal and VM install; log `transport-focused-test-retry.log`.
- `modules_plan_parity::authenticated_transport_is_local_to_one_admission_and_limit_policy`: 1 passed (3.84 s), same-path mutation and lower byte/allocation limits.
- `modules_package_chain::diamond_of_package_artifacts_runs_from_artifacts_in_any_dependency_order`: 1 passed (13.73 s), reordered dependency sets, missing/duplicate rejection, source-free execution.
- `modules_plan_parity::corrupt_or_foreign_artifact_authority_fails_without_source_fallback`: 1 passed (3.77 s).

Initial integration harness build failed due to an already-tracked stale module path in `telos-core/tests/core/mod.rs` (`entry_domain_hostile_artifact.rs`); corrected to existing tracked `runtime_intrinsic_entry_domain_hostile_artifact.rs` without disabling the test. Initial errors retained in logs. Successful rebuilt harness `core-cf7b349081dbe3ff`, preserved Universe artifact via `TELOS_TEST_FULL_TELOSC_PATH`. Seven actual tests passed. Feature-off build and further release qualification deferred at 3.8 GiB available; no current-producer Universe claim. No compiler or benchmark process left active. No commit/push.

## Next specific importer discriminator

`import_callable_analysis_records` invokes `import_callable_binding_rows`, which already validates dense binding ordinal order and imports each binding denotation into `BindingState`. It later invokes `import_callable_denotations`, which repeats binding ordinal validation, allocates a vector sized to all bindings, and relocates each present binding denotation again. The caller only consumes `denotations.expressions`; the binding vector is dropped. The public helper has independent budget tests and must retain its existing contract. A private expression-only path can be investigated, with mandatory malformed binding rejection retained through the earlier binding import. This is a source-confirmed duplicate operation, not a measured hotspot yet. Use existing allocation diagnostic boundaries (stages 0–15) to aggregate exclusive time and record counts per import; separately attribute stage 5 (denotations) and stage 14 (body fingerprint) before selecting the implementation. Do not conflate cumulative allocator-requested bytes with peak resident memory.

Candidate D0-build timing was contaminated by an overlapping duplicate run, stopped after discovery; the interrupted run is retained under `evidence/acq-020-transport-reuse-20261208-072221/`. Exclude that cold timing from qualification.

Independent direct rerun of the plan-parity test without the prescribed Universe/stack environment overflowed its stack; the same executable with `TELOS_TEST_FULL_TELOSC_PATH` and `RUST_MIN_STACK=33554432` passed in 4.21 s. Both logs retained (`transport-plan-parity-test.log`, `transport-plan-parity-test-preserved-universe.log`); this is a repeated test, not an eighth distinct passing case. Independent Measure parity and feature-off/release qualification remain unrun in this slice.
