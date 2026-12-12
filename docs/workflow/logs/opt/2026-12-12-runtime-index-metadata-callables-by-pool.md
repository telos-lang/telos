# Runtime metadata — select callable candidates by pool

Date: 2026-12-12
Subplan: [Ticket 22](../../plans/compiler-optimization-next/22-index-metadata-callables-by-pool.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt22-pool.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt22-pool.log), [opt22-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt22-recheck.log).

## Problem and implemented change

`bind_declaration_method_semantics` scanned every callable per declaration. In `telos-core/src/typing/loader.rs`, `LoadedSemanticMetadata` lazily retains `PoolCallableIndex` via OnceLock. Index exact callable and declaration owners; merge instance/class/inherent candidates, sort/deduplicate original ordinals, then retain original binding predicates in `modules/materialize.rs`. Restricted to pool 0 and exact bundle pointer/Arc identity; replaced or other pools use scans. Index owns keys and bundle Arc; retained memory not measured.

## Verification and measurements

Actual Universe candidate ordinal parity for every declaration. Initial scan 243.097 ms vs build 7.803 + lookup 3.393; recheck 261.127 vs 7.961 + 4.202 ms (~21.47x including build). 1255025 scan visits vs 2436 selected ordinals. Two single instrumented runs; not VM bootstrap wall attribution. Both tests passed.

Reproduce: `TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" cargo test -p telos-core --lib optimization_pool_callable_index_matches_universe_scan -- --ignored --nocapture`.

## Remaining gates

End-to-end executable materialization parity, pool replacement/duplicate stress, retained memory, package pools, actual VM time and release. Worktree contains unrelated baseline shim; verify clean before broader certification.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
