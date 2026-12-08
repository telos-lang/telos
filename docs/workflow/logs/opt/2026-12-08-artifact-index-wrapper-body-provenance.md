# Index eligible runtime wrapper body candidates

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven
Subplan/task: [ACQ-010](../../plans/archon-check-performance-qualification/tickets/ACQ-010-index-wrapper-body-provenance.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Debug 2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9 → a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-native-context-reuse-wrapper-index.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-native-context-reuse-wrapper-index.md)

## Problem and baseline

Wrapper evidence collection repeated scans and stable callable clones across activations to find eligible installed bodies.

## Implemented change

telos-core/src/artifact/validate/wrapper.rs::collect_wrapper_body_evidence sorts a fallibly allocated scratch vector of eligible exact stable keys and original order, traverses activations once, binary-searches candidate ranges. Preserve exact installed method receiver/body identity, exclude nested lexical closures, keep ambiguity rejection and unchanged normalization/certificate checks. Retain streaming fallback/oracle.

## Verification and results

wrapper_body_evidence_binds_installed_bytes_getter_and_rejects_mutations passed, including indexed/linear parity for valid and altered lexical activation provenance plus hostile certificate cases. Four shared candidate commands passed.

| WCA detailed debug | Before ms | After ms |
|---|---:|---:|
| Cold wrapper evidence | 1046.832 | 1287.240 |
| Warm wrapper evidence | 1045.362 | 1004.037 |

Cold regressed; warm modest improvement, no demonstrated isolated wall-time win. The ~1 s bootstrap was removed later by ACQ-011, not by this index.

Raw evidence: [2026-12-08-context-executable-authority-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-context-executable-authority-debug/) · [2026-12-08-native-context-wrapper-index-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Scratch allocation is fallible but not debited to cumulative artifact ledger; qualify accounting, large candidates and release. Keep structural-only status.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original shared record: [native signature context reuse](2026-12-08-semantic-reuse-native-signature-context.md).
