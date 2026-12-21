# Evidence index

Evidence in this directory belongs to the `archon-check-performance-qualification` plan.

## Accepted

- `2026-12-07-isolated-state-release/` — observer-off corrected release `archon check` matrix. This remains the authoritative absolute wall-time baseline.
- `2026-12-07-phase-attribution-release/` — first-generation detailed real-CLI observability matrix for `cli`, `measure`, `weave-composable-api`, `weave`, and `ecom`. Valid attribution evidence; retained for instrumentation-generation comparison.
- `2026-12-07-phase-attribution-drilldown-release/` — initial second-generation detailed attribution matrix. Adds link/semantic/finalization decomposition and incremental-graph stable-key/dependency-key timing. `OVERVIEW.md` is the cross-package summary.
- `2026-12-07-phase-attribution-release-v2/` — fresh replication using the same `3b7e0896...` second-generation binary. All 10 checks passed; `OVERVIEW.md` is the latest five-workload package-level comparison and every raw JSON has an adjacent `.summary.md` rendering.
- `2026-12-07-semantic-update-attribution-release/` — focused `cli` / `measure` / WCA cold+warm semantic-update decomposition using binary `fdef90933f66...`. All 6 checks passed; `SEMANTIC-ATTRIBUTION.md` records 99.8%+ semantic direct-child coverage and identifies `module_bodies` as the remaining coarse owner.
- `2026-12-07-semantic-module-body-attribution-release/` — final Q2 focused matrix using binary `49a3d8097a6d...`. All 6 checks passed; `SEMANTIC-ATTRIBUTION.md` records 99.82–99.91% semantic coverage and `MODULE-BODY-ATTRIBUTION.md` fully decomposes the former module-body bucket, with downstream callable-body convergence owning 98.6–99.9% of it.

Every package attribution sample is a fresh process. State-cold samples clear package-root compiler-state directories for the standalone copied dependency closure; state-warm samples retain the state produced by the cold sample.

## Rejected / diagnostic only

- `2026-12-07-invalid-detached-worktree-attempt/` — rejected harness attempt. The detached repository worktree activated workspace discovery and failed before package checking because canonical Universe was validated as an ordinary workspace member. The recorded millisecond values are not performance evidence.

Temporary smoke outputs under `/tmp` are not plan evidence.
