---
ticket_code: T0162
legacy_id: ACQ-008
---

# opt.compile.archon.indexed-runtime-execution-authority — Index runtime execution-authority requirements and witnesses

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-native-context-executable-authority.md](../../plans/optimization/compiler/archon/analysis/post-acq004-native-context-executable-authority.md) · Result: [2026-12-08-artifact-index-runtime-execution-authority.md](../../logs/opt/2026-12-08-artifact-index-runtime-execution-authority.md)

## Problem and measured basis

Runtime execution-authority validation scanned requirements and availability witnesses in both directions and linearly found modules.

## Implemented contract

telos-compiler-artifact/src/module_world_v5.rs: bounded sorted borrowed module/witness indexes and matched-witness vector; budget through both Universe and package loaders. Keep original requirement/witness order, exact witness predicate, reverse checks, eager dependencies and source-import fallback.

## Result and evidence

| WCA detailed debug | Before ms | After ms |
|---|---:|---:|
| Cold authority validation | 654.051 | 11.001 |
| Warm authority validation | 692.202 | 10.750 |
| Warm Universe load | 4605.407 | 3767.443 |

64.4x warm phase improvement, sequential single samples only.

Source: Debug 8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c → 2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-post-acq004-priorities-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-post-acq004-priorities-debug/) · [2026-12-08-context-executable-authority-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-context-executable-authority-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Focused V3/V5 differential test and zero-budget case passed. Full round_trip_test: 22 pass, 2 fail (legacy V17 item budget; type-form schema 55 != 41); independent baseline for failures not established.
- [ ] Remaining gates: Keep both failures open; cover multiple witnesses, external/eager and fallback cases, hostile admission and matched release. Candidate bucket scans may remain quadratic locally.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
