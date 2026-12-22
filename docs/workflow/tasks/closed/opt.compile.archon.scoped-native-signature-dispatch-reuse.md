---
ticket_code: T0163
legacy_id: ACQ-009
---

# opt.compile.archon.scoped-native-signature-dispatch-reuse — Reuse native-only signature dispatch within one semantic phase

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 semantic**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-native-context-reuse-wrapper-index.md](../../plans/optimization/compiler/archon/analysis/post-acq004-native-context-reuse-wrapper-index.md) · Result: [2026-12-08-semantic-reuse-native-signature-context.md](../../logs/opt/2026-12-08-semantic-reuse-native-signature-context.md)

## Problem and measured basis

Per-provider CheckingContext construction repeatedly rebuilt native-only dispatch and scanned the native surface catalog; WCA 769 constructions per signature phase.

## Implemented contract

checker/context.rs::NativeSignatureContextCache shares exact native-only authority within one candidate signature phase, deduplicates static catalog owners, retains complete/incomplete distinction, replays ordered native callable-owned binder registrations, verifies same scoped append-only store/declaration authority, and falls back on mismatch. Private cached query variants preserve public APIs; no broader evolving dispatch substitution.

## Result and evidence

| WCA warm detailed debug | Before | After |
|---|---:|---:|
| Signature phase ms | 9673.285 | 927.573 |
| Native dispatch ms | 5989.034 | 7.427 |
| Native constructions | 769 | 1 |
| Native setup ms | 8572.140 | 486.498 |

768 hits; CLI 213 contexts → 1 construction and 212 hits. Single debug samples.

Source: Debug 2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9 → a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-context-executable-authority-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-context-executable-authority-debug/) · [2026-12-08-native-context-wrapper-index-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Focused cache test with 21 binders, mapping replacement, incomplete resolver and canonical fingerprints passed; 26 integration tests plus wrapper differential (28 focused tests total for shared slice); four commands and strict attribution passed.
- [ ] Remaining gates: Full semantic product parity, altered source attachment coverage, hostile artifact cases and matched release. ACQ-013 separately owns native availability receipt reuse.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.

## Related planning proposal

[03-share-native-dispatch-in-impl-and-trait-passes.md](../../plans/optimization/compiler/incremental/03-share-native-dispatch-in-impl-and-trait-passes.md) is the supporting planning record. [Current scope and acceptance](../open/opt.compile.incremental-query-locality.md) belong to T0038.


## Residual scope

- Proposal 03 follow-up and qualification are owned by [T0038](../open/opt.compile.incremental-query-locality.md). The closed scope above remains unchanged.
