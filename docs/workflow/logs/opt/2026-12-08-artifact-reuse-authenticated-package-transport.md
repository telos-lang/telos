# Artifact admission — reuse authenticated borrowed transport slices

Date: 2026-12-08  
Subplan/task: [ACQ-021](../../plans/archon-check-performance-qualification/tickets/ACQ-021-reuse-authenticated-package-transport.md), T0050  
Status: STRUCTURAL_VERIFIED — focused Ecom matrix and seven focused tests passed; no measured speedup.  
Source: feat/const-data, HEAD `89fa9338f45d5be29527602568db8453853e3abb` plus dirty source. Attribution-only debug SHA-256 `8963c6a31359dd66fbb0ca47962a766439ff5fba45f1eb3afec4e8ebfea4a54f`; candidate `524240a4cfbc9815b77f7bc1ce708771cceb28a0c816f757e36e498034b611af`; same Universe SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

## Problem and change

ACQ-020 measured four Ecom exact-hit admissions with eight successful compiler-wire decodes. Source review established each decoded member is parsed/authenticated a second time before metadata/executable/test-entry materialization. This is not an independent trust boundary: immutable original slice and identical ValidationLimits inside the same synchronous admission. Return validated borrowed compiler section slices with the decoded wire; retain the matching package digest and reorder by the same verified index. Use existing materializers unchanged. No container directory retained; no new persisted receipt, no semantic reuse across admission contexts. The original transactional parse still checks integrity, compatibility and bounded allocation. Second parse previously used a separate temporary section budget and is unnecessary; required materialization remains cumulatively charged. No raw byte identity rehash for telemetry.

## Verification and measurements

[Raw evidence](../../plans/archon-check-performance-qualification/evidence/acq-020-attribution-20261208-071824/), `ecom` and `ecom-transport-reuse` matrices, attribution JSON, provenance and source diffs. Candidate debug build passed in 16.53 s. Both matrices 4/4 passed, strict new attribution analyzer 4/4, graph and body analyzers 2/2 each on applicable provider-executing reports. Body recomputations 1181/0/689/0; exact historical restore 1; unchanged/reversion zero root captures. Eight successful same-transaction transport reuses in D0-check, corresponding to eight fewer full container parses in source. Single samples, not observer-off release or statistically qualified A/B. Candidate cold build overlapped a duplicate run that was stopped; exclude cold sample from timing qualification.

| Scenario | Prior wall ms | Candidate wall ms | Prior set ms | Candidate set ms | Second parses eliminated |
|---|---:|---:|---:|---:|---:|
| D0-build | 37736.750 | 38792.930 | 3416.932 | 3406.643 | 12 |
| D0-check | 5020.702 | 5307.262 | 2475.638 | 2606.168 | 8 |
| E2-private-dependency-body | 17289.775 | 17434.706 | 2123.806 | 2084.227 | 8 |
| E2-private-dependency-body-restored | 4989.478 | 5047.658 | 2429.186 | 2508.819 | 8 |

All displayed wall samples increased; the cold candidate is excluded from timing qualification; exact-hit +5.71%. No net latency benefit established; no isolated parse timer or heap measurement. Some producer-bound artifact identities changed between candidates; comparisons are separate isolated builds. Keep structural reduction distinct from measured performance; repeated balanced observer-off A/B required. If that shows material regression, reconsider the slice. Test and qualification updates below.

## Remaining risks and follow-up

Broader hostile/resource/producer and source-free qualification pending; tests explicitly cover direct corrupt bytes and changed limits, dependency order and missing/duplicate owners. Cross-set relocated prefix reuse gated by ACQ-020. Next measure internal callable-analysis families and duplicate metadata/test-entry decode; preserve all mandatory wire, proof and native relocation checks. No closure of T0050 or cumulative release certification.

## Focused regression update

Seven actual focused tests passed. The initial incorrect unit filter matched zero; corrected filter passed 3/3. Integration build initially failed due to stale tracked test module path, fixed to existing source filename. Four integration cases passed including new borrowed-slice mutation/limit/source-removal/retry test. Detailed test logs and next importer discriminator: [analysis](../../plans/archon-check-performance-qualification/analysis/artifact-admission-import-attribution.md). Feature-off build deferred at 3.7 GiB free; baseline binaries and Universe preserved.
