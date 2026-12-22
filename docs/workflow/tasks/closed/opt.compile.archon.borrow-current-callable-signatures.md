---
ticket_code: T0159
legacy_id: ACQ-004
---

# opt.compile.archon.borrow-current-callable-signatures — Eliminate per-body deep callable signature snapshots

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — historical repeated release comparison; broader qualification open**
Priority: **P0 semantic**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.incremental-query-locality](../open/opt.compile.incremental-query-locality.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [callable-body-initial-critical-path.md](../../plans/optimization/compiler/archon/analysis/callable-body-initial-critical-path.md) · Result: [2026-12-07-semantic-borrow-current-callable-signatures.md](../../logs/opt/2026-12-07-semantic-borrow-current-callable-signatures.md)

## Problem and measured basis

Four body-demand sites cloned and destroyed complete owned signature tables to work around overlapping read/mutation lifetimes. Initial release clone construction alone was WCA 2004.55 ms, Ecom root 1312.00 ms, CLI 414.72 ms, Measure 90.15 ms; drop exposure was debug-only.

## Implemented contract

In telos-semantic/src/session.rs, make DownstreamCallableBodyState borrow current signatures and dispatch; revalidate_downstream_callable_body and revalidate_conformance_witness_body return optional ready analyses, then integrate_downstream_callable_body publishes after the immutable borrow ends. Remove snapshot constructor/drop wrappers from module first pass, initial downstream, settled reanalysis and module-value pass. Preserve tentative reads, terminal outcomes, effective signature updates and recomputed disposition on revisits; never hold a stale pass-wide snapshot.

## Result and evidence

| Package | State | Prior median ms | Candidate median ms | Candidate MAD ms | Reduction |
|---|---|---:|---:|---:|---:|
| cli | cold | 4201.39 | 3465.62 | 33.41 | 17.51% |
| cli | warm | 4103.60 | 3447.28 | 18.06 | 15.99% |
| measure | cold | 3661.96 | 3288.25 | 1.52 | 10.20% |
| measure | warm | 3671.56 | 3279.51 | 26.61 | 10.68% |
| ecom | cold | 23254.78 | 20392.82 | 183.20 | 12.31% |
| ecom | warm | 7078.82 | 5239.62 | 135.22 | 25.98% |
| weave-composable-api | cold | 8645.55 | 6153.47 | 75.81 | 28.83% |
| weave-composable-api | warm | 8612.66 | 5937.40 | 17.69 | 31.06% |

Three state-cold and five state-warm observer-off release samples per package; 32/32 successful. Same Universe, fresh process per sample, isolated package closure, Darwin 25.5.0 arm64, rustc 1.99.0-nightly (af3d95584 2026-07-09). Detailed attribution is separate (8 commands); snapshot outcomes/sites empty. Recorded before/after build fingerprints and dirty source diffs mean the medians are historical candidate comparisons, not isolated clean-commit causal estimates.

Source: Baseline release 72e22ce169a5d7aa43a2ab25141b6c4ec0a97746 / c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d; candidate 89fa9338f45d5be29527602568db8453853e3abb / 0fe1bb35480509360fc90a0d094719e93607bef2e7db34ae41e94577dc8f4f9a; retained source-code.diff and status.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-07-acq-004-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-acq-004-debug/) · [acq-004-release-2026-12-07-235913](../../logs/planning/optimization/compiler/archon/evidence/acq-004-release-2026-12-07-235913/) · [2026-12-07-acq-001-003-release-walltime](../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-acq-001-003-release-walltime/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Debug build passed, 2 lifecycle tests and 18 selected semantic integration tests passed. Release build and four-package repeated matrix completed. Historical detailed reports contain nanosecond interval defects; corrected recorder later passes strict checks (see ACQ-006/qualification note).
- [ ] Remaining gates: Complete Q3 full edited-source/terminal parity, feature-off and broader package tests as applicable. The deferred ACQ-005 formal dependency replay consolidation is not implemented; do not label it complete.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.

## Planning links

- [optimization/ide/inference/baseline-signatures.md](../../plans/optimization/ide/inference/baseline-signatures.md)
