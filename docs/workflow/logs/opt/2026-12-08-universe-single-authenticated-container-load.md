# Remove redundant Universe container digest read

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven
Subplan/task: [ACQ-006](../../plans/archon-check-performance-qualification/tickets/ACQ-006-universe-single-authenticated-load.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Candidate debug 8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c; historical release comparator not an isolated A/B.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-universe-signature-priorities.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-universe-signature-priorities.md)

## Problem and baseline

Archon separately read and parsed the Universe container just to obtain a digest before loading it. Historical release digest phase cost 52–57 ms; replacement of the file between reads could mismatch digest and loaded authority.

## Implemented change

archon/src/toolchain.rs::load_inner derives digest from LoadedUniverseArtifact::artifact_digest after the authenticated loader returns. Retain file validation, complete section admission, allocation budget and materialization. No source-free or check-only shortcut.

## Verification and results

Instrumented check/build, six CLI/Measure/WCA debug commands and strict initial-phase interval checks passed; 26 selected semantic integration tests passed for the combined slice. The recorder timestamp correction is a separate measurement-quality change: one epoch regression (8193 spans) passes, 18286 additional spans have no overlap/boundary errors.

| Metric | Before | After |
|---|---:|---:|
| Separate digest read/parse phase | Present, 52–57 ms historical release | Absent in 6/6 new detailed debug reports |
| Isolated matched latency A/B | N/A | Not collected |

Raw evidence: [2026-12-08-post-acq004-priorities-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-post-acq004-priorities-debug/) · [acq-004-release-2026-12-07-235913](../../plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Run matched release comparison and relevant artifact/feature-off tests. Do not infer a measured 52–57 ms wall-time saving or weaken admission. Recorder corrections remain under T0090 qualification ownership.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.
