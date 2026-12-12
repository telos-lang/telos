# Semantic source lookup — index callable body locations

Date: 2026-12-12
Subplan: [Ticket 08](../../plans/compiler-optimization-next/08-index-source-body-locations.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [README.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/README.md), [opt08-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt08-scale.log), [opt0308-recheck-build.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt0308-recheck-build.log).

## Problem and implemented change

Repeated full scans and callable ID reconstruction for parsed bodies. `telos-semantic/src/{module_functions,semantic_shard,session}.rs` introduce `CallableSourceIndex` with exact identity-to-location mapping and source-order module function enumeration. Batch canonical IDs by module. Rebuild on source replacement; exact source pointer gate; retain scan fallback and original first-match, ordinal and definition-origin semantics. Additional class/member, completeness and advisory enumeration uses batch/direct IDs.

## Verification and measurements

Three alternating debug pairs; lookup excludes index construction unless stated.

| Functions | Original scan ms | Indexed lookup ms |
|---:|---:|---:|
| 16 | 0.656167 | 0.009834 |
| 64 | 26.040208 | 0.047875 |
| 256 | 2243.843750 | 0.205375 |

Entire candidate shard setup at 256: 14.874333 ms; lookup plus setup ~15.080 ms, ~148.8x against original lookup alone (conservative; no old setup included). At 1024 only candidate setup measured (47.202793 ms). Six focused tests passed after the extra enumeration changes; generation/ordinal and exact impl-member selection, module function completeness.

Reproduce: `cargo test -p telos-semantic --lib --features perf-observability source_callable_index_matches`; `cargo test -p telos-semantic --lib --features perf-observability source_callable_index_debug_scale -- --ignored --nocapture`.

## Remaining gates

Class-member scale, isolated construction attribution, direct body handoff, wider production parity and clean release. Semantic qualification used the baseline shim.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
