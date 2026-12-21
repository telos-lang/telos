---
ticket_code: T0167
legacy_id: ACQ-013
---

# opt.compile.archon.native-owner-availability-receipts — Reuse native-owner availability under exact resolver scope

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P1 semantic**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/optimization/compiler/archon/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md) · Result: [2026-12-08-semantic-native-owner-availability-receipts.md](../../logs/opt/2026-12-08-semantic-native-owner-availability-receipts.md)

## Problem and measured basis

After native dispatch reuse, repeated native availability resolution still consumed 436.537 ms WCA warm.

## Implemented contract

checker/context.rs::NativeSignatureContextCache::native_availability borrows the phase LinkedTypeResolver; key per module under exact declaration/linked/prelude/external scope and retained current static-definition Arc. Different Arc invalidates receipts; unknown resolver falls back. Compare live borrowed resolver data address, not vtable-sensitive wide pointer; retain Arc against address ABA. ProjectedRecordKeyResolver delegates resolution; keep binder replay.

## Result and evidence

| Workload warm | Contexts | Misses | Hits | Availability ms |
|---|---:|---:|---:|---:|
| CLI | 213 | 16 | 197 | 8.182 |
| Measure | 31 | 29 | 2 | 15.565 |
| Ecom | 227 | 39 | 188 | 21.107 |
| WCA | 769 | 45 | 724 | 26.811 |

WCA availability 436.537 → 26.811 ms (93.86%); signature 927.573 → 527.884 ms. Measure has little reuse. Single debug samples.

Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Focused module/Arc/resolver separation and binder parity regression passed after correcting initial wide-pointer false misses. Shared 53 tests, feature-off check and 8/8 commands/strict attribution passed.
- [ ] Remaining gates: Full regression, source/resolver shadowing changes, release A/B; no reuse across revisions or arbitrary resolver scopes.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
