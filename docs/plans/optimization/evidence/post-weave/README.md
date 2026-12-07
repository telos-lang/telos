# Post-Weave Optimization Evidence (Ranks 0–14)

Executed on `feat/const-data` (`7c441349ce9c4c81d30d71b4e1709cce09626744+`).

Rank status describes the result verified for that rank; it does not automatically close a parent ticket. Current ticket states and remaining acceptance are authoritative in the linked ticket files.

## Summary of Matched Ecom Release Gains (Phase 0 -> Phase 4)

| Benchmark | Phase 0 Baseline | Phase 2 (Ranks 3–4, 9–11) | Phase 3 (Ranks 15–18) | Phase 4 (Rank 19) | Total Speedup |
|---|---:|---:|---:|---:|---:|
| `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | 181.73 ms/iter | **166.28 ms/iter** | **1.58x** |
| `pricingStressBatch` | 2643.83 ms/iter | 2128.50 ms/iter | 1749.46 ms/iter | **1677.84 ms/iter** | **1.58x** |
| `signedFiscalRoundingBatch` | 165.45 ms/iter | 125.54 ms/iter | 98.15 ms/iter | **90.15 ms/iter** | **1.84x** |

## Per-Rank Logs

| Rank | Ticket(s) | Log | Status |
|---:|---|---|---|
| 0 | `opt.compile.qualification-baseline` + `opt.runtime.ecom-attribution` | [rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md](rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md) | `MEASURED_VERIFIED` |
| 1 | `opt.semantic.finite-grant-certification` / `opt.semantic.finite-grants-and-static-budget-boundary` | [rank-01-opt.semantic.finite-grant-certification.md](rank-01-opt.semantic.finite-grant-certification.md) | `FOCUSED_TESTED` |
| 2 | `opt.semantic.historical-binder-index` / `opt.semantic.type-parameter-history-index` | [rank-02-opt.semantic.historical-binder-index.md](rank-02-opt.semantic.historical-binder-index.md) | `FOCUSED_TESTED` |
| 3 | `opt.data.component-field-access-specialization (slice A)` | [rank-03-opt.data.component-field-access-specialization-slice-a.md](rank-03-opt.data.component-field-access-specialization-slice-a.md) | `FOCUSED_TESTED` |
| 4 | `opt.data.borrowed-string-primitive-access` | [rank-04-opt.data.borrowed-string-primitive-access.md](rank-04-opt.data.borrowed-string-primitive-access.md) | `FOCUSED_TESTED` |
| 5 | `opt.compile.freshness-order-and-projection` | [rank-05-opt.compile.freshness-order-and-projection.md](rank-05-opt.compile.freshness-order-and-projection.md) | `FOCUSED_TESTED` |
| 6 | `opt.artifact.authenticated-admission-reuse` | [rank-06-opt.artifact.authenticated-admission-reuse.md](rank-06-opt.artifact.authenticated-admission-reuse.md) | `FOCUSED_TESTED` |
| 7 | `opt.artifact.shared-dependency-artifact-bytes` | [rank-07-opt.artifact.shared-dependency-artifact-bytes.md](rank-07-opt.artifact.shared-dependency-artifact-bytes.md) | `FOCUSED_TESTED` |
| 8 | `opt.frontend.parser-consumption` / `opt.frontend.parser-cursor-consume-without-token-clone` | [rank-08-opt.frontend.parser-consumption.md](rank-08-opt.frontend.parser-consumption.md) | `FOCUSED_TESTED` |
| 9 | `opt.call.predecoded-call-sites (slice A)` | [rank-09-opt.call.predecoded-call-sites-slice-a.md](rank-09-opt.call.predecoded-call-sites-slice-a.md) | `MEASURED_VERIFIED` |
| 10 | `opt.call.predecoded-call-sites (slice B)/C/D` (+ `opt.bytecode.compact-bytecode-cache-site-storage`) | [rank-10-opt.call.predecoded-call-sites-slices-bcd.md](rank-10-opt.call.predecoded-call-sites-slices-bcd.md) | `MEASURED_VERIFIED` |
| 11 | `opt.runtime.route-plan-publication-prevalidation` | [rank-11-opt.runtime.route-plan-publication-prevalidation.md](rank-11-opt.runtime.route-plan-publication-prevalidation.md) | `MEASURED_VERIFIED` |
| 12 | `opt.semantic.definitive-relation-scope` | [rank-12-opt.semantic.definitive-relation-scope.md](rank-12-opt.semantic.definitive-relation-scope.md) | `FOCUSED_TESTED` |
| 13 | `opt.semantic.flow-transfer-identity` + `opt.semantic.cfg-dirty-worklist` | [rank-13-opt.semantic.flow-transfer-identity-and-cfg-dirty-worklist.md](rank-13-opt.semantic.flow-transfer-identity-and-cfg-dirty-worklist.md) | `FOCUSED_TESTED` |
| 14 | `opt.semantic.probe-local-exact-reuse` | [rank-14-opt.semantic.probe-local-exact-reuse.md](rank-14-opt.semantic.probe-local-exact-reuse.md) | `FOCUSED_TESTED` |
| 15 | `opt.bytecode.interpreter-frame-registerization (slice A)` | [rank-15-opt.bytecode.interpreter-frame-registerization-slice-a.md](rank-15-opt.bytecode.interpreter-frame-registerization-slice-a.md) | `CLOSED_NO_CHANGE` |
| 16 | `opt.call.bound-exact-call-fast-path` + `InvokeAssociatedFamilyPack` | [rank-16-opt.call.bound-exact-call-fast-path-check.md](rank-16-opt.call.bound-exact-call-fast-path-check.md) | `DEFERRED / IMPLEMENTED` |
| 17 | `opt.heap.ecom-allocation-gc-pressure` (`ConstructData` stack buffers) | [rank-17-opt.heap.ecom-allocation-gc-pressure-construct-data.md](rank-17-opt.heap.ecom-allocation-gc-pressure-construct-data.md) | `MEASURED_VERIFIED` |
| 18 | `opt.runtime.numeric-operator-specialization` (`TryRuntimeIntrinsic` Int ops) | [rank-18-opt.runtime.numeric-operator-specialization.md](rank-18-opt.runtime.numeric-operator-specialization.md) | `MEASURED_VERIFIED` |
| 19 | `RIF Phase G` (`~/`, `%`) + `ProductStorage` inline words | [rank-19-RIF-phaseG-ProductStorage.md](rank-19-RIF-phaseG-ProductStorage.md) | `MEASURED_VERIFIED` |
