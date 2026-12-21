---
ticket_code: T0170
legacy_id: ACQ-016
---

# opt.compile.archon.exact-historical-generation-restoration — Restore exact retained generation instead of recompiling after reversion

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 incremental**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.package-build-scheduling-and-incrementality](../open/opt.compile.package-build-scheduling-and-incrementality.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [historical-generation-reuse.md](../../plans/optimization/compiler/archon/analysis/historical-generation-reuse.md) · Result: [2026-12-08-historical-generation-restoration.md](../../logs/opt/2026-12-08-historical-generation-restoration.md)

## Problem and measured basis

A→B→A still compiled Measure despite retaining exact original BuildKey and object; engine only looked at current pointer.

## Implemented contract

telos-core/src/incremental/engine.rs::build_inner and exact_generation_matches probe exact historical key after input scan for typed validated producers only. Verify package/profile, all producer families, complete modules/dependencies, manifest object binding, object digest and ordinary typed admission; fail closed to current/cold path. Force-cold bypass. Existing atomic current/index/projection promotion; Restored disposition, no new artifact or graph read. FnMut validator can reject historical then admit current.

## Result and evidence

| Metric | Before | After |
|---|---:|---:|
| Ecom reversion debug wall ms | 14656.40 | 7768.50 |
| Recomputed bodies | 327 | 0 |
| Measure same-candidate reversion, evicted vs retained ms | 12465.31 | 4476.30 |
| Historical restore | 0 | 1 |

Edited Ecom wall increased 19368.12 → 21645.88 ms; no changed-input gain claim.

Source: Debug 240b65e893ac337accf08c2494187e655ee5a9fa92f6429f9ea3d5b991774188 → d92bf968c06bffacfc107cfa58e9770fc293841c955e0fb43a44d2c22233ed27. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [ecom-dependency-reversion-candidate-20261208-061804](../../logs/planning/optimization/compiler/archon/evidence/ecom-dependency-reversion-candidate-20261208-061804/) · [historical-generation-reuse-20261208-062527](../../logs/planning/optimization/compiler/archon/evidence/historical-generation-reuse-20261208-062527/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: 15/15 non-live-Universe incremental integration tests (one Universe-writing test excluded); 4/4 Ecom; 10/10 Measure builds (history retained and original manifest evicted) passed. Crash/pointer, corrupt/missing object, altered producer/dependency/package and force-cold cases.
- [ ] Remaining gates: No semantic check-only historical probe, no recovery without valid current manifest, no GC/retention policy, no protection against fully forged coherent source-manifest claim beyond existing trust model. Full parity suite, concurrency, release qualification pending.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
