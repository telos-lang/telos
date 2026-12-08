# Index lexical child prototypes for captured-cell mutation proof

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — focused debug; release qualification open
Subplan/task: [ACQ-019](../../plans/archon-check-performance-qualification/tickets/ACQ-019-indexed-nested-prototype-capture-adjacency.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Debug d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e → b5bc10a306878e3e66169a897301bd64a74f42e1bc2f7b1615bd40e3569a1f6c. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [executable-provenance-indexes.md](../../plans/archon-check-performance-qualification/analysis/executable-provenance-indexes.md)

## Problem and baseline

captured_cell_may_change scanned every prototype repeatedly when following possible aliases through nested children.

## Implemented change

telos-core/src/artifact/validate.rs::NestedPrototypeIndex builds sorted parent/child pairs and binary-searches each parent range. Includes all lexical children, including unreachable siblings; preserves order, conservative mutation and backward CFG reachability. 2 MiB optional scratch ceiling and fallible exact scan fallback. No memoized mutation conclusion.

## Verification and results

nested_capture_index_matches_scan_including_sibling_and_forwarded_writes passed, including invalid parent/site and local/upvalue differential. Core selected 31 eventual passes, four Ecom commands, unchanged semantic work counts and exact historical restoration.

| Ecom unchanged detailed debug | Before ms | After ms |
|---|---:|---:|
| Dataflow (all spans) | 379.451 | 249.028 |
| Universe provenance (shared with ACQ-018) | 674.376 | 284.881 |
| Combined wall (shared) | 5972.440 | 5275.923 |

No isolated A/B of adjacency alone; both indexes in same candidate. Edit wall rose 19408.860 → 20001.492 ms.

Raw evidence: [intrinsic-registry-20261208-063924](../../plans/archon-check-performance-qualification/evidence/intrinsic-registry-20261208-063924/) · [storage-admission-20261208-065034](../../plans/archon-check-performance-qualification/evidence/storage-admission-20261208-065034/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Broader cyclic/large hostile cases and resource accounting; profile repeated reachable-write/cyclic traversal before further work; release A/B, embedded source denial and producer freshness open.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original combined record: [executable provenance indexes](2026-12-08-executable-provenance-indexes.md). Both indexes were measured together.
