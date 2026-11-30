# Current performance state

**As-of:** 2026-11-30, migration at HEAD `9c848a004` on feat/const-data.
The worktree contains concurrent changes. **No new benchmark has been run.**
The current revision has no certified baseline established by this workspace
migration. The rows below are historical anchors, not current measurements.

## Measurement coverage

| Domain | Last available anchor in migrated material | Historical result / qualification | Current status |
|---|---|---|---|
| VM throughput and dispatch | [July scoreboard](history/vm-optimization/SCOREBOARD.md), last updated 1d2baea | Skynet 2.7× Wren user time at an earlier cut; comparison stale at scoreboard HEAD | Rebaseline |
| Value/layout A/B | [Structured representation store](../../benchmarks/results/README.md) | Named main baseline value16-ab_cand; both recorded arms dirty, revision f0e51699 | Inspect freshness; do not treat main label as current HEAD |
| Cold compiler / Universe | [P7 report](runs/2026-10-19-perf003-p7/REPORT.md), f2550f719 | 15.13–30.28× faster with artifact on four workloads; 80 successful cold rows | Rebaseline source vs artifact |
| Warm compilation | [P7 report](runs/2026-10-19-perf003-p7/REPORT.md) | Medians 5.151 ms source vs 5.081 ms artifact, 20 samples per mode | Rebaseline incremental workloads |
| VM execution from P7 | [Raw runtime](runs/2026-10-19-perf003-p7/RAW-RUNTIME.csv) | All 20 attempts RUNTIME_ERROR, empty output detail | Blocked historically; rerun correctness gate first |
| Peak RSS | [P7 memory](runs/2026-10-19-perf003-p7/MEMORY.md) | Cold and warm process peaks available; not retained memory | Rebaseline; no leak conclusion |
| Focused test feedback | [October report](runs/2026-10-27-rapid-feedback/rapid-test-feedback-performance-2026-10-27.md), 2f3b60886 | 175.42 s source test vs 3.34 s median fresh artifact test; 1 vs 3 samples, test profile | Rebaseline with current producer identity |
| Allocation budgets / artifact integrity | [P7 certification](runs/2026-10-19-perf003-p7/R.G6-R.G7-CERTIFICATION.md) | Historical N=373,069,634 bytes, N/N−1/retry discriminator | Recheck against new schema and source |
| Math, collections, RNG | [Workload sources](../../benchmarks/) | Available workloads; no new timing evidence in migrated bundle | Establish coverage and results |
| Family/route dispatch, static evaluation | Current implementation undergoing change | No matched current measurements in migrated bundle | Define probes once correctness fixtures pass |

## Baseline policy

A current baseline is a named, successful, reproducible run at an exact source
revision (or retained dirty patch), with a known binary/build and environment,
raw repetitions, correctness evidence and metric scope. Promotion requires
review; a historical best, source inspection or failed execution is not a
baseline. Keep a separate baseline per domain/profile/host class where
comparability requires it.

Update this page when a new published run is accepted. Do not change historical
anchors or their status without evidence. See [probe backlog](probes/README.md).
