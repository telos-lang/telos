---
ticket_code: T0160
legacy_id: ACQ-006
---

# opt.compile.archon.universe-single-authenticated-load — Remove redundant Universe container digest read

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven**
Priority: **P1 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-universe-signature-priorities.md](../../plans/optimization/compiler/archon/analysis/post-acq004-universe-signature-priorities.md) · Result: [2026-12-08-universe-single-authenticated-container-load.md](../../logs/opt/2026-12-08-universe-single-authenticated-container-load.md)

## Problem and measured basis

Archon separately read and parsed the Universe container just to obtain a digest before loading it. Historical release digest phase cost 52–57 ms; replacement of the file between reads could mismatch digest and loaded authority.

## Implemented contract

archon/src/toolchain.rs::load_inner derives digest from LoadedUniverseArtifact::artifact_digest after the authenticated loader returns. Retain file validation, complete section admission, allocation budget and materialization. No source-free or check-only shortcut.

## Result and evidence

| Metric | Before | After |
|---|---:|---:|
| Separate digest read/parse phase | Present, 52–57 ms historical release | Absent in 6/6 new detailed debug reports |
| Isolated matched latency A/B | N/A | Not collected |

Source: Candidate debug 8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c; historical release comparator not an isolated A/B.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-post-acq004-priorities-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-post-acq004-priorities-debug/) · [acq-004-release-2026-12-07-235913](../../logs/planning/optimization/compiler/archon/evidence/acq-004-release-2026-12-07-235913/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Instrumented check/build, six CLI/Measure/WCA debug commands and strict initial-phase interval checks passed; 26 selected semantic integration tests passed for the combined slice. The recorder timestamp correction is a separate measurement-quality change: one epoch regression (8193 spans) passes, 18286 additional spans have no overlap/boundary errors.
- [ ] Remaining gates: Run matched release comparison and relevant artifact/feature-off tests. Do not infer a measured 52–57 ms wall-time saving or weaken admission. Recorder corrections remain under T0090 qualification ownership.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
