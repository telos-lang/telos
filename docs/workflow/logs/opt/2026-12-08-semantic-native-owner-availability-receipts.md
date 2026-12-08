# Reuse native-owner availability under exact resolver scope

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — focused debug; release qualification open
Subplan/task: [ACQ-013](../../plans/archon-check-performance-qualification/tickets/ACQ-013-native-owner-availability-receipts.md) · [opt.compile.incremental-query-locality](../../tasks/open/opt.compile.incremental-query-locality.md)
Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md)

## Problem and baseline

After native dispatch reuse, repeated native availability resolution still consumed 436.537 ms WCA warm.

## Implemented change

checker/context.rs::NativeSignatureContextCache::native_availability borrows the phase LinkedTypeResolver; key per module under exact declaration/linked/prelude/external scope and retained current static-definition Arc. Different Arc invalidates receipts; unknown resolver falls back. Compare live borrowed resolver data address, not vtable-sensitive wide pointer; retain Arc against address ABA. ProjectedRecordKeyResolver delegates resolution; keep binder replay.

## Verification and results

Focused module/Arc/resolver separation and binder parity regression passed after correcting initial wide-pointer false misses. Shared 53 tests, feature-off check and 8/8 commands/strict attribution passed.

| Workload warm | Contexts | Misses | Hits | Availability ms |
|---|---:|---:|---:|---:|
| CLI | 213 | 16 | 197 | 8.182 |
| Measure | 31 | 29 | 2 | 15.565 |
| Ecom | 227 | 39 | 188 | 21.107 |
| WCA | 769 | 45 | 724 | 26.811 |

WCA availability 436.537 → 26.811 ms (93.86%); signature 927.573 → 527.884 ms. Measure has little reuse. Single debug samples.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Full regression, source/resolver shadowing changes, release A/B; no reuse across revisions or arbitrary resolver scopes.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original combined record: [wrapper bootstrap, provenance, availability](2026-12-08-check-wrapper-bootstrap-provenance-availability.md).
