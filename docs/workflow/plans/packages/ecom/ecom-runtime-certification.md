# Ecom runtime certification status

| Field | Value |
| --- | --- |
| Status | PARTIAL |
| Updated | 2026-12-05 |
| Branch | `feat/const-data` |
| Audited commit | `ee2353800356419d94cbba071c1b23b6056637da` |

This record tracks the certification closure requested by the Ecom runtime audit. The remediation code remains in the audited commit. This pass gathered evidence with existing binaries and left implementation and test files unchanged.

## Change boundary

The shared worktree contains parallel changes in `telos-semantic/src/checker/`, `telos-semantic/src/db/`, `telos-semantic/src/types/`, `telos-observability/src/metric.rs`, and optimization planning and tracking documents. They remain untouched. After those changes appeared, verification used the already compiled Archon and Telos binaries. No Cargo command or Rust binary build was run afterward. Archon target outputs were directed under `/tmp/telos-ecom-audit-ee235380-*`; its incremental package and test state is also kept under `examples/ecom/.telos` and was not cleaned or restored.

The debug Archon binary reports source revision `ee2353800356419d94cbba071c1b23b6056637da`, build time `2026-12-05T02:37:09Z`, and `Universe: live`. The existing release Archon binary reports source revision `d50def8f84ef3610fbfedd7ed4a540a7db5ef9aa`, build time `2026-12-04T23:51:21Z`, and `Universe: live`. The release result is execution evidence. It does not certify a release binary built from the audited commit.

The pinned toolchain is `nightly-2026-07-10`; the available compiler reports `rustc 1.99.0-nightly (af3d95584 2026-07-09)` on `aarch64-apple-darwin`. Focused Cargo runs cleared `RUSTFLAGS` and `RUSTC_WRAPPER`. Archon commands used the existing binaries and directed target outputs under the isolated `/tmp` directories.

## Verification results

### Focused Rust gates

These gates completed before the parallel edit was noticed:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib iteration_and_assumed_family_requirement_recipes_use_installed_module_pool -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic --test semantic class_side_owner_specialization_supports_unsaturated_and_dynamic_receivers_without_incidents -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib case_provenance -- --nocapture --test-threads=1
TELOS_UNIVERSE_ARTIFACT='' TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-case-dispatch-state RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core compiler_case_trait_dispatch -- --nocapture --test-threads=1
```

| Gate | Result |
| --- | --- |
| `telos-core --lib iteration_and_assumed_family_requirement_recipes_use_installed_module_pool` | 1 passed, 0 failed |
| `telos-semantic --test semantic class_side_owner_specialization_supports_unsaturated_and_dynamic_receivers_without_incidents` | 1 passed, 0 failed |
| `telos-compiler-artifact --test semantic_world_callable_analysis_test` | 32 passed, 0 failed |
| `telos-core --lib case_provenance` | 14 passed, 0 failed |
| `telos-core --test core compiler_case_trait_dispatch` with isolated state | 2 passed, 0 failed |

The materialization selector used the library unit-test target. The receiver specialization selector used the `semantic` integration-test target. The latter directly verifies the existing regression; its Dynamic assertion remains limited to `AnalysisStatus::DynamicBoundary`.

### Ecom debug and release runtime lanes

The debug command used the Archon binary built from the audited commit. The release command used the pre-existing release binary identified above. Both selected the expected 84 runtime entries from 87 total registrations.

| Lane | Passed | Failed | Skipped | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Debug | 84 | 0 | 0 | 3 |
| Existing release binary | 84 | 0 | 0 | 3 |

The full debug command was:

```sh
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-audit-ee235380-debug/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-debug/state RUSTFLAGS='' RUSTC_WRAPPER='' target/debug/archon test --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-ecom-audit-ee235380-debug/target --lib --lane runtime --offline
```

The existing release command used the matching release target directory:

```sh
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-audit-ee235380-release/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-release/state RUSTFLAGS='' RUSTC_WRAPPER='' target/release/archon test --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-ecom-audit-ee235380-release/target --lib --lane runtime --offline
```

The three filtered entries are benchmarks, not runtime tests: `pricingEnterpriseBatch`, `pricingStressBatch`, and `signedFiscalRoundingBatch` in `examples/ecom/src/stress.telos`. The `archon test` default registration kinds exclude benchmarks. They were run in the `archon bench` lane; measurements and the timeout/retry are recorded below.

Each of the three original sorting tests passed individually in debug:

- `typedSortUsesFieldSpecificOrderingEvidence`: 1/1
- `multiKeySortUsesLaterKeyWhenEarlierKeyIsEqual`: 1/1
- `fullQueryFiltersSortsProjectsAndLimits`: 1/1

All five generated-property and boundary probes passed individually:

- `stockRoundTripBoundaries`: 1/1
- `signedFiscalRoundingBoundaries`: 1/1
- `generatedIntegerExecution`: 1/1
- `generatedStockRoundTrips`: 1/1
- `generatedSignedFiscalRounding`: 1/1

The three generated tests call `requireGeneratedSuccess`, which asserts 100 valid examples and zero discarded examples. Their passing results establish those counters for this run. The full debug and existing-release catalogs also passed with the original `query.telos` sorting source intact.

### Ecom benchmark lane

Benchmarks ran with the existing debug `target/debug/archon` binary (source revision `ee2353800356419d94cbba071c1b23b6056637da`, build time `2026-12-05T02:37:09Z`, `Universe: live`) and the Ecom library unit target. The post-run HEAD snapshot was `5e026c0ab2dfa5b930a6ba0f50711d959f4ee22d`; a later read-only status check observed `0320baba028f98e60d242d367bf383b04c0c10db`. The existing binary does not certify either later revision. Archon's `bench` command enters its incremental target builder; it has no artifact-only/no-build flag. The pre-existing `unit-lib-ecom.telosc` artifact had SHA-256 `d25742ee4252588d7a57a1db5c77e6de93ea20f5628bf542274e354da4ef648a` both before and after the benchmark commands. No Cargo or Rust binary build command was run. Archon may update ignored `.telos` state as part of this flow; that state was not cleaned or restored.

The first command used the default 120-second timeout. The retry disabled that timeout for the stress registration:

```sh
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-audit-ee235380-debug/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-debug/state RUSTFLAGS='' RUSTC_WRAPPER='' target/debug/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-ecom-audit-ee235380-debug/target --lib --offline
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-audit-ee235380-debug/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-debug/state RUSTFLAGS='' RUSTC_WRAPPER='' target/debug/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-ecom-audit-ee235380-debug/target --lib --filter pricingStressBatch --timeout 0 --offline
```

The first invocation selected all three benchmark registrations. `pricingStressBatch` exceeded the default 120-second per-benchmark timeout, so it was rerun alone with the timeout disabled. Results:

| Registration | Work per invocation | Test ID | Result | Measured iterations | Warmup iterations | Measured total | Average |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| `pricingEnterpriseBatch` | 10,000 orders | `f1ef97e4bcd41327f9d9c27037e4e199` | PASS | 5 | 3 | 22,422,316,209 ns | 4,484,463,241 ns/iter |
| `pricingStressBatch` | 100,000 orders | `ef7059edd7708c6510c0e0aa987f98f9` | PASS on unbounded retry | 5 | 3 | 160,058,086,042 ns | 32,011,617,208 ns/iter |
| `signedFiscalRoundingBatch` | 10,000 rate applications | `7a55e19e71741976c17da394cd1360a7` | PASS | 5 | 3 | 18,234,693,125 ns | 3,646,938,625 ns/iter |

The default-timeout invocation selected 3 of 87 catalog entries and exited 1 after `2 passed, 1 failed, 0 skipped, 84 filtered out`; the failure was `pricingStressBatch: body after 120s`. The retry selected 1 of 87 and exited 0 with `1 passed, 0 failed, 0 skipped, 86 filtered out`. Archon's harness performs three warmups, then at least five measured invocations; it reports one integer average and no distribution or median. These are single-run debug measurements, not a controlled profile comparison or statistical performance baseline. A concurrent Rust test compilation was visible during the first lane, so host isolation was not established.

### Local release benchmark and architecture handoff

The repository's [GitHub Releases API](https://api.github.com/repos/telos-lang/telos/releases?per_page=10) returned an empty list, and its [latest-release endpoint](https://api.github.com/repos/telos-lang/telos/releases/latest) returned 404. I used the latest local release-target pair instead: `target/release/archon` 0.1.0 (built `2026-12-04T23:51:21Z`) and `target/release/telos` 0.1.0 (built `2026-12-04T23:51:20Z`). Both report source revision `d50def8f84ef3610fbfedd7ed4a540a7db5ef9aa`, host `aarch64-apple-darwin`, and `Universe: live`. Their SHA-256 values are `7a305f7d91d021edb22c4d01527055b0b249950a572ddbae8baa0ae1c881afcd` and `7b5cf92b61904a5081bcf584f51ea52904cc25147d9c5416971d35f2d2fa514d`. These binaries predate the current worktree HEAD `0320baba028f98e60d242d367bf383b04c0c10db`.

The release run used `target/release/archon`; the separate Telos CLI binary was verified but does not run `@bench` registrations. Archon links the Telos compiler/runtime crates and runs the VM in process. The same Ecom artifact SHA-256, `d25742ee4252588d7a57a1db5c77e6de93ea20f5628bf542274e354da4ef648a`, and the same three Test IDs were used in both runs.

The release invocation selected all three registrations and passed. Its exact command was:

```sh
TELOS_UNIVERSE_ARTIFACT=/tmp/telos-ecom-audit-ee235380-release/universe.telosc TELOS_UNIVERSE_STATE=/tmp/telos-ecom-audit-ee235380-release/state RUSTFLAGS='' RUSTC_WRAPPER='' target/release/archon bench --toolchain . --manifest-path examples/ecom/Archon.toml --target-dir /tmp/telos-ecom-audit-ee235380-release/target --lib --offline --timeout 0
```

| Registration | Work per invocation | Debug ns/iter (`ee235380`) | Local release ns/iter (`d50def8`) | Observed ratio |
| --- | ---: | ---: | ---: | ---: |
| `pricingEnterpriseBatch` | 10,000 orders | 4,484,463,241 | 292,563,691 | 15.33x |
| `pricingStressBatch` | 100,000 orders | 32,011,617,208 | 3,133,501,266 | 10.22x |
| `signedFiscalRoundingBatch` | 10,000 rate applications | 3,646,938,625 | 177,749,550 | 20.52x |

Each release measurement used 3 warmups and 5 measured invocations. The invocation selected 3 of 87 catalog entries and exited 0 with `3 passed, 0 failed, 0 skipped, 84 filtered out`. A process snapshot during the release run showed Archon as the only matching Archon/Cargo/Rust compiler process; this does not establish complete host isolation.

The reported `BENCH ns/iter` values are execution measurements, not end-to-end command times. Archon performs target selection, incremental semantic analysis/compilation or cache validation, artifact loading, and VM setup before entering `execute_bench_direct_entry`. That function performs 3 warmups, starts the timer, then measures 5–5,000 whole nullary invocations until at least 5 ms has elapsed. The timer includes VM call/dispatch overhead and the benchmark function body; it excludes semantic analysis, compilation, artifact loading, VM creation, and warmups. All three Ecom registrations are module functions, so no per-iteration instance-receiver construction is measured. No separate semantic-analysis or compilation duration was collected; command wall time must not be treated as either runtime-only or compiler-only time.

The release host reports roughly 10–21x lower time per invocation than the debug host for the same byte-identical Ecom artifact. This is a real observed gap for these local runs, but it does not isolate the Rust release profile: the host binaries come from different source revisions, and a concurrent Rust test compilation was visible during the debug run. The Ecom artifact is captured with Debug profile metadata in both cases. Pricing uses one function at 10,000 and 100,000 orders; release time rose 10.71x for 10x the order count, while debug rose 7.14x. That is a single-run descriptive scaling signal, not an asymptotic or throughput claim. These workloads do not isolate VM opcodes, allocations, or GC, and do not measure compiler performance.

For a controlled architectural comparison, build both host binaries from the same source revision with the same Rust profile, keep the Ecom artifact, dependencies, and Universe byte-identical, avoid concurrent compilation, and run repeated independent samples with a real timeout. Record cold or warm semantic/build timings separately from the per-entry `BENCH` results. A strict fixed-artifact run would need a direct harness around the loaded artifact because `archon bench` always enters Archon's incremental target builder.

### Artifact observations

The debug and release Ecom package artifacts have the same raw SHA-256, `d25742ee4252588d7a57a1db5c77e6de93ea20f5628bf542274e354da4ef648a`, and inspection digest `c72f3946bce293a01acea3796a304bb5e65ba3374a6005abaaaf8bb9bd4c9e50`. The Ecom executable section is schema 32 and records portable bytecode ABI 18. `capture.rs` selects `CompilationProfileV1::Debug` for V32 capture, so the release-hosted run does not establish a separate release artifact profile.

The tracked `artifacts/universe.telosc` has raw SHA-256 `68459bd5e5a3bf87178f2540fb18ad474348a34ee5695181059d4bc65218c916` and inspection digest `22332b4cda560f25dd5f7544bf2c50ff7e801c3c1487c940e7a7ec0ae1864ea8`. A pre-existing Telos CLI reported a valid seven-section container and a `SEMANTIC_WORLD` section schema of 51. The current source defines Semantic World V52.

The Ecom dependency inspection listed `hypothesis` fingerprint `1359d8fb80f35a9f44ff213813fd4119`, `measure` fingerprint `68a9887337c80b6b79ae1e26caaa5ded`, and `testkit` fingerprint `661eb9edb58e5b7e82701d04f4be1561`. These are artifact `Fingerprint128` values, not file SHA-256 values. The built-in Universe project is also listed; its tracked artifact digest is above. The Ecom inspection reported `SEMANTIC_WORLD` section schema 19 and `EXECUTABLE` schema 32. Source constants identify the semantic payload schema as V52, executable schema as V32, and bytecode ABI as V18.

A targeted sorting test also passed with `TELOS_UNIVERSE_ARTIFACT_STRICT=1`. The Archon binary reports `Universe: live`, a mode fixed at Rust build time, and the isolated artifact paths were not created. The test result does not establish runtime loading of the tracked artifact. Container inspection used a Telos binary built from source revision `d50def8f84ef3610fbfedd7ed4a540a7db5ef9aa`; current-reader artifact admission remains unverified.

## Ordered closure work

| Priority | Requirement | Current state |
| --- | --- | --- |
| P0 | Recertify exact committed HEAD | Debug runtime passed on the exact-source Archon binary. The release runtime passed through an older pre-existing binary; exact-head release certification remains open. |
| P0 | Add executable coverage for A-P03, A-P05, and A-P10 | Not added. The audit reports semantic coverage for mixed immediate/binding and repeated reads, but the formal-image matrix still covers immediate checked calls. A-P10 needs the immutable-binding source fixture and assertions for exactly two initialization anchors. |
| P1 | Add exact hostile admission cases | Not added. Existing A-N07/A-N12/A-N15 mutations exercise related paths, not the required reservation bypass, scratch release, and distinct producer facts. A-N13/N14/N16 need a source-backed fixture with multiple arms, constructor parameters, and callable authority. A-N18 still needs full Semantic World V51 rejection coverage. |
| P1 | Verify tracked/default Universe runtime loading | Open. The existing Archon binaries are built in live-source mode. Static container verification does not establish current-reader runtime admission of the tracked artifact. |
| P1 | Run materialization regression | Passed 1/1 on the exact-source focused Rust run. |
| P1 | Strengthen Dynamic owner-specialization assertions | Existing regression passed 1/1. Direct `DynamicType` owner binding, the original `Future<Dynamic>.value(Option<Dynamic>::None)` case, and the unsaturated foreign generic argument remain unasserted. The genuine owner-conflict regression remains in `call.rs`. |
| P2 | Record sorting, property, and benchmark results | Completed above. All three debug and local release benchmark registrations have measurements; the debug stress case required an unbounded retry after the default timeout. |
| P2 | Identify the three filtered catalog entries | Completed: the three `@bench` entries above; runtime test lane excludes them. |
| P2 | Supersede the obsolete audit status | This document is the current record; the historical audit links here. |

## Remaining gates and limits

The A-P03/A-P05 executable fixtures, A-P10 formal-image fixture, exact hostile fixtures, Dynamic specialization assertions, full-world V51 rejection case, and current-head release binary were not produced in this pass. Source and test edits were outside the authorized scope for this pass, which covered evidence collection and status or tracking documents. This record keeps those gates open.

Full workspace certification, same-revision debug/release Ecom comparison, and repeated statistical performance sampling were not part of the executed gates. The release artifact profile and tracked Universe runtime path also remain open. No source or test changes should be inferred from the PASS results above; they certify only the commands and binaries recorded here.

When source and test edits are permitted, continue in this order: add A-P10 on the existing formal-image path; add the exact hostile mutations and their source-backed fixture; add the exact Dynamic specialization assertions while retaining the owner-conflict check; then run focused final-head tests and certify with release and artifact-mode binaries built from the same source revision. Update this record with the exact binary provenance and gate outcomes.

## Selected debug runtime catalog

The following 84 entries were listed by the debug `archon test --catalog` invocation and selected by the 84-of-87 runtime run above. The catalog file SHA-256 is `d7c73cb4374f0b02782cf456b2bb952e1f5352597cee8c56e4288eb8b6dcc5bb`.

```text
ecom::lib::accounting::<module-behavior>::admitsBalancedJournal()  b09815806ef7d3bc7b288496c807a1ac  test
ecom::lib::accounting::<module-behavior>::rejectsUnbalancedJournal()  b1a2031fbf6135a6e4e6afa85fd7db40  test
ecom::lib::auditing::<module-behavior>::attributeTransformSurvivesFamilyActivation()  62fed4a338378588875897bb202b9c45  test
ecom::lib::authorization::<module-behavior>::staticPermissionClassifierRetainsItsValue()  6dd6ad191e9a016c27b5c58bfb2dccb7  test
ecom::lib::capability_workflow::<module-behavior>::associatedTypesComposeAValidatedPricingPipeline()  3ac16fb7e12f757a8afe082510727d89  test
ecom::lib::catalog::<module-behavior>::bundleRecursivelyRequiresStock()  6909231da0f636842cc2b81dbcaeb8ce  test
ecom::lib::cold_chain::<module-behavior>::affineTemperatureAndDifferenceSuffixesRemainDistinct()  6e6343ca12689c2cf1a937be4b0e4940  test
ecom::lib::commands::<module-behavior>::typedCommandReturnsExactResponse()  367a869606309b908268120aafca653a  test
ecom::lib::commercial_units::<module-behavior>::commercialSuffixCallsRetainValueClassifiers()  f2b963188fb899aad5b1210054ed2930  test
ecom::lib::commercial_units::<module-behavior>::exactChargesRoundOnceAfterAggregation()  1f1d923ca18ebaf915cf8c554dbdb1a9  test
ecom::lib::commercial_units::<module-behavior>::mixedUnitAndCurrencySuffixesComposeInBothDirections()  81892518c337b811e1198af507e3cb26  test
ecom::lib::dispatch_pricing::<module-behavior>::callableRoutesAgreeWithDirectMultiDispatch()  c986c1dacc4f18ee44413b10d3bcf202  test
ecom::lib::dispatch_pricing::<module-behavior>::dispatchUsesRuntimeVariantThroughRootType()  7928a3430c7ade5a7071b0da4ff55ef0  test
ecom::lib::dispatch_pricing::<module-behavior>::patternFamilyPreservesDistinctSelectors()  37baa3a89168bad252c2b34f30a97565  test
ecom::lib::documents::<module-behavior>::documentKeyDeterminesLookupResult()  2a0997b67fb3c65a7db1db34ae7ed51b  test
ecom::lib::events::<module-behavior>::typedTopicSelectsOnlyItsPayload()  60495c330d3fe9e138a8ef64daeac85c  test
ecom::lib::fiscal::<module-behavior>::compileTimeAndRuntimeFiscalQuotesAgree()  9c2f1cc401ee6d32dc00dbd3825b4202  test
ecom::lib::fiscal::<module-behavior>::exportPolicyAndExemptionAreStaticallyIndexed()  89e8ea573f48d6c9f224e2a3076f8b2f  test
ecom::lib::fiscal::<module-behavior>::rationalRateIsCanonical()  3d8c570ae9af463e8af2ceb45a2e5be5  test
ecom::lib::fiscal::<module-behavior>::signedRoundingHasSymmetricTies()  ca370b351a442266dd6845462370557b  test
ecom::lib::fixtures::<module-behavior>::purchaseToPayRequiresApprovalAndThreeWayMatching()  92ba89d4a311dbf26994dce907ccaed2  test
ecom::lib::fixtures::<module-behavior>::reportResultTypeDependsOnMetric()  aa7b2898c219d44dc477fd427cbdfdf5  test
ecom::lib::fixtures::<module-behavior>::supplierQuoteUsesDirectionallyTypedExchangeRate()  fedbd016e082569f2d34cd030e2cecbb  test
ecom::lib::foundation::<module-behavior>::typedPriceCarriesCurrencyAndUnit()  b4b628d5d00d5d9c16993feee6847bfc  test
ecom::lib::generated_properties::<module-behavior>::generatedIntegerExecution()  22090709fb923592a99135896ff59db6  test
ecom::lib::generated_properties::<module-behavior>::generatedSignedFiscalRounding()  256f8f98a0aa40cd6c7a92b07365a465  test
ecom::lib::generated_properties::<module-behavior>::generatedStockRoundTrips()  9b7ff50b9cca3a2664617a895a94ff08  test
ecom::lib::generated_properties::<module-behavior>::signedFiscalRoundingBoundaries()  a77e1603cb50761de1f9c95efe19e610  test
ecom::lib::generated_properties::<module-behavior>::stockRoundTripBoundaries()  a4a111f37a2e5155a4a0de4cb5a21065  test
ecom::lib::historical_pricing::<module-behavior>::associatedVariantConstructionPreservesType()  c1fa1fed8a4d0e631e218e0f29b171e6  test
ecom::lib::historical_pricing::<module-behavior>::exactLiveUnboundAndFrozenPricingAgreeInOneWorld()  535cb05ecf5a4545ae998712449305a7  test
ecom::lib::historical_pricing::<module-behavior>::historicalPriceDoesNotReadNewPolicyConfiguration()  7f04332704a1165fa78dd3fa108bec04  test
ecom::lib::inventory::<module-behavior>::reservationPreservesStockInvariant()  2a08aeeda03f045a99e07482a791d70e  test
ecom::lib::literal_resolution::<module-behavior>::bindingBackedSuffixIsExactlyAnOrdinaryCall()  94ec8406d770d246a735c9e4927686b8  test
ecom::lib::literal_resolution::<module-behavior>::fractionalLiteralUsesFloatCallableWithoutCoercingMeasure()  7baab5d97313799613aab3d6d2dbbb33  test
ecom::lib::literal_resolution::<module-behavior>::lexicalShadowingSelectsLocalCallableInsteadOfImportedBinding()  0983df6586e07a93fe2f3aed2699c754  test
ecom::lib::logistics_measure::<module-behavior>::crossPackageStaticDimensionalArithmetic()  1546093f0bf42cf924a3fd99041fcced  test
ecom::lib::manufacturing::<module-behavior>::precomputedPackagingFeedsOperationalBom()  d4cc5145f8a1c960cbd11db7a4e78050  test
ecom::lib::manufacturing::<module-behavior>::recursiveBillOfMaterialsConsolidatesComponents()  699f51e4ad2211eeb65426eff757244b  test
ecom::lib::organization::<module-behavior>::tenantScopeIsNotInferredFromIdentityType()  9cf1b70baf87327652f0fc6605829c0d  test
ecom::lib::packaging_units::<module-behavior>::domainOwnedDimensionsAndAssociatedResults()  896b57caeaa8be290a1fe1c7686fd859  test
ecom::lib::packaging_units::<module-behavior>::packagingConversionToOperationalStockIsChecked()  160d81b1bd5862d61ad45427b2f70491  test
ecom::lib::parcel::<module-behavior>::authenticationSchemeDeterminesCredentialType()  3ded844fbaf7f329896f70c0ab1b46a8  test
ecom::lib::parcel::<module-behavior>::capturedPaymentRetainsOrderAndAmount()  cfefceb2ff02156e0213c6a2f73c20a5  test
ecom::lib::parcel::<module-behavior>::countryCompatibilityStillRequiresRuntimeValidation()  e88a71ca8c7b0ed6b9f9f6f82eb5dceb  test
ecom::lib::parcel::<module-behavior>::shippingServiceAndDestinationShareRegion()  bed945b33e7ba965e53794cb64aa4bbe  test
ecom::lib::policies::<module-behavior>::boundFamilyRetainsPolicyReceiver()  e231ee0e6ebbe5783e991690eab354e0  test
ecom::lib::policies::<module-behavior>::closuresComposeIndependentPolicies()  a9053c58699ef9905820b810871f67f6  test
ecom::lib::pricing::<module-behavior>::stackedPricingProducesExplainableQuote()  570c2caffd0906baabddb92e9f74553f  test
ecom::lib::product_shapes::<module-behavior>::hiddenSlotIsStateButNotPublicBehavior()  05d2f3ae0ef8afe19101c74f2193c1fb  test
ecom::lib::product_shapes::<module-behavior>::paymentTermFactoriesPreserveDefaults()  77f7c3e9c741fc55a3148df1d03d9e55  test
ecom::lib::product_shapes::<module-behavior>::productCompositionPreservesNamedComponents()  34f19394b5bf4fa700ae619dd08aa214  test
ecom::lib::production_measure::<module-behavior>::precomputedProductionProfileMatchesRuntimeEvaluation()  8db6cf032a30b3e97c9fd9f94b9758c6  test
ecom::lib::production_measure::<module-behavior>::productionProfileRespondsToRuntimeInputs()  8f9f8c4f4cfa88659b76537f7c3c3a3a  test
ecom::lib::properties::<module-behavior>::reserveThenReleaseRestoresEverySmallStockState()  5fb3713e13a053ec3d1d218a1dad4bab  test
ecom::lib::properties::<module-behavior>::roundedRateIsMonotoneAndOddAcrossSignedDomain()  c8a721cb1d52fcce978c8fcbc641268d  test
ecom::lib::query::<module-behavior>::absentLimitReturnsEveryMatchedRow()  6d4d0b6a447b4d401c3ad6b2589b35e4  test
ecom::lib::query::<module-behavior>::booleanPredicateCompositionIsStructural()  a588f95eed8908c459ca9a63fccab846  test
ecom::lib::query::<module-behavior>::constrainedFieldMethodDispatch()  c5a3c7937f2ca7ac06e54e4a37ee7241  test
ecom::lib::query::<module-behavior>::equalityPredicateCarriesCaseLocalEqEvidence()  5e80cff45c60f7330a41c7bf3d832a40  test
ecom::lib::query::<module-behavior>::equalityPredicatePreservesFieldValueCorrelation()  48df446af3d8c510d956a27a7716faae  test
ecom::lib::query::<module-behavior>::fullQueryFiltersSortsProjectsAndLimits()  071fddcdeec1e04d3284ae3875f936ae  test
ecom::lib::query::<module-behavior>::multiKeySortUsesLaterKeyWhenEarlierKeyIsEqual()  4e1dc34fc72bae9f4fbf06263f88f4d0  test
ecom::lib::query::<module-behavior>::nullableFieldPredicatesPreserveOptionalElementType()  22748d2908ed3c94c44dde9f811d8e01  test
ecom::lib::query::<module-behavior>::orderFieldGadtCarriesExactValueType()  abaef654f44f6bcf31382b5c627b87c7  test
ecom::lib::query::<module-behavior>::orderedPredicateCarriesCaseLocalPartialOrdEvidence()  2d8d7da22c62ff08abb3e8ae3ab3f423  test
ecom::lib::query::<module-behavior>::pairSelectionComputesPairResultType()  f2b99cdf4844422a54d11175bacbb2c1  test
ecom::lib::query::<module-behavior>::selectionGadtComputesProjectedResultType()  5b790bf32605ca645717eaa075d59a03  test
ecom::lib::query::<module-behavior>::typedSortUsesFieldSpecificOrderingEvidence()  0f5f7dbe3f178e08b1bc797f024a6124  test
ecom::lib::query::<module-behavior>::wholeSelectionReturnsTheOriginalOrder()  1111eac672cf7e840bd5db60b436ba8c  test
ecom::lib::query::<module-behavior>::zeroLimitProducesNoRows()  aadc5f505ec0a32adbe1f15bf2cc98b1  test
ecom::lib::report_packs::<module-behavior>::completePackExpansionPreservesLabels()  7f7beecf7e63b36a21436ded29ec3db2  test
ecom::lib::report_packs::<module-behavior>::heterogeneousReportsRetainArityAndTypes()  5b3de365e6346860e9c73ffd0af2c5ad  test
ecom::lib::report_packs::<module-behavior>::typedFieldEvaluatorFeedsHeterogeneousReport()  f02ec3a6b7e4915001c43a62c14729c5  test
ecom::lib::repository::<module-behavior>::optimisticWriteRejectsStaleRevision()  e2da67085e048e04c7c4bd6879e3f3a1  test
ecom::lib::sales::<module-behavior>::orderLifecycleHasTypedTransitions()  703d7b989883498116fc814b2bdff7c2  test
ecom::lib::schema::<module-behavior>::appliedEntityTypesDoNotCollapseToRawClass()  8e5bddb6be5a30dd3bddebb99036d76b  test
ecom::lib::schema::<module-behavior>::exactVariantAndSumHaveDifferentStructuralClassification()  c739165e881c3d8ecdd514ca91ff6ecc  test
ecom::lib::schema::<module-behavior>::staticValueArgumentsSurviveRuntimeReification()  671816e3d9991fd9b54e3c96b48e9d39  test
ecom::lib::simulation::<module-behavior>::fullReturnRestoresStockAndRejectsDuplicateRefund()  2f30afa26d842a89d7013eabfb7365eb  test
ecom::lib::simulation::<module-behavior>::repeatedCheckoutDoesNotReserveOrChargeAgain()  66fb5d30a58152e3f78a2f5c2a624ae4  test
ecom::lib::stress::<module-behavior>::batchTotalsAgreeAcrossScale()  f858bd9e5ef87affa345692097f3fa73  test
ecom::lib::workflows::<module-behavior>::checkoutProducesQueryableOrderAndBalancedJournal()  73d33c96f28630f93b1111c72d49a2c0  test
ecom::lib::workflows::<module-behavior>::declinedPaymentLeavesOriginalStockUnchanged()  a3552601e89b6a26336d67a278dce902  test
```
