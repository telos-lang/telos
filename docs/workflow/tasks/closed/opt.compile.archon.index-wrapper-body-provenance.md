---
ticket_code: T0164
legacy_id: ACQ-010
---

# opt.compile.archon.index-wrapper-body-provenance — Index eligible runtime wrapper body candidates

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven**
Priority: **P1 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-native-context-reuse-wrapper-index.md](../../plans/optimization/compiler/archon/analysis/post-acq004-native-context-reuse-wrapper-index.md) · Result: [2026-12-08-artifact-index-wrapper-body-provenance.md](../../logs/opt/2026-12-08-artifact-index-wrapper-body-provenance.md)

## Problem and measured basis

Wrapper evidence collection repeated scans and stable callable clones across activations to find eligible installed bodies.

## Implemented contract

telos-core/src/artifact/validate/wrapper.rs::collect_wrapper_body_evidence sorts a fallibly allocated scratch vector of eligible exact stable keys and original order, traverses activations once, binary-searches candidate ranges. Preserve exact installed method receiver/body identity, exclude nested lexical closures, keep ambiguity rejection and unchanged normalization/certificate checks. Retain streaming fallback/oracle.

## Result and evidence

| WCA detailed debug | Before ms | After ms |
|---|---:|---:|
| Cold wrapper evidence | 1046.832 | 1287.240 |
| Warm wrapper evidence | 1045.362 | 1004.037 |

Cold regressed; warm modest improvement, no demonstrated isolated wall-time win. The ~1 s bootstrap was removed later by ACQ-011, not by this index.

Source: Debug 2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9 → a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-context-executable-authority-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-context-executable-authority-debug/) · [2026-12-08-native-context-wrapper-index-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: wrapper_body_evidence_binds_installed_bytes_getter_and_rejects_mutations passed, including indexed/linear parity for valid and altered lexical activation provenance plus hostile certificate cases. Four shared candidate commands passed.
- [ ] Remaining gates: Scratch allocation is fallible but not debited to cumulative artifact ledger; qualify accounting, large candidates and release. Keep structural-only status.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
