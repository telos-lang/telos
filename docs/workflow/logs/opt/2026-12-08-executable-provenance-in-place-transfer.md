# Consume working provenance state and join in place

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — focused debug; release qualification open
Subplan/task: [ACQ-012](../../plans/archon-check-performance-qualification/tickets/ACQ-012-in-place-executable-provenance-transfer.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md)

## Problem and baseline

Abstract execution duplicated stack provenance state across linear transfers and allocated replacement vectors on joins.

## Implemented change

telos-core/src/artifact/validate.rs::analyze_prototype_provenance consumes one working clone of stored incoming state; only conditional successor splitting clones again. SetLocal mutates working copy. merge_provenance_values joins elementwise, skips equal facts, retains exact stack height and requeue iff changed, unchanged Unknown/Exact/Conflict lattice and validation failures.

## Verification and results

Differential lattice test enumerates Unknown, Conflict and distinct Exact facts; selected capture, scratch, cyclic CFG, installation, package and wrapper hostile regressions (22 core) passed. Shared 53 tests, feature-off and 8/8 commands passed.

| WCA warm detailed debug | Before ms | After ms |
|---|---:|---:|
| Entire provenance | 889.645 | 670.584 |
| Dataflow | N/A | 356.889 |
| Forwarded authority | N/A | 283.965 |

24.62% aggregate phase reduction in combined single-sample candidate; individual copy-removal contributions not isolated.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Full regression and release; ACQ-018/019 address remaining scans separately. No weakening of alias or proof checks.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original combined record: [wrapper bootstrap, provenance, availability](2026-12-08-check-wrapper-bootstrap-provenance-availability.md).
