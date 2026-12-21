---
ticket_code: T0166
legacy_id: ACQ-012
---

# opt.compile.archon.in-place-executable-provenance-transfer — Consume working provenance state and join in place

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P1 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/optimization/compiler/archon/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md) · Result: [2026-12-08-executable-provenance-in-place-transfer.md](../../logs/opt/2026-12-08-executable-provenance-in-place-transfer.md)

## Problem and measured basis

Abstract execution duplicated stack provenance state across linear transfers and allocated replacement vectors on joins.

## Implemented contract

telos-core/src/artifact/validate.rs::analyze_prototype_provenance consumes one working clone of stored incoming state; only conditional successor splitting clones again. SetLocal mutates working copy. merge_provenance_values joins elementwise, skips equal facts, retains exact stack height and requeue iff changed, unchanged Unknown/Exact/Conflict lattice and validation failures.

## Result and evidence

| WCA warm detailed debug | Before ms | After ms |
|---|---:|---:|
| Entire provenance | 889.645 | 670.584 |
| Dataflow | N/A | 356.889 |
| Forwarded authority | N/A | 283.965 |

24.62% aggregate phase reduction in combined single-sample candidate; individual copy-removal contributions not isolated.

Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Differential lattice test enumerates Unknown, Conflict and distinct Exact facts; selected capture, scratch, cyclic CFG, installation, package and wrapper hostile regressions (22 core) passed. Shared 53 tests, feature-off and 8/8 commands passed.
- [ ] Remaining gates: Full regression and release; ACQ-018/019 address remaining scans separately. No weakening of alias or proof checks.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
