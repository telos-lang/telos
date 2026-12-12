# Semantic wire validation — reuse validated declaration-shell ordering

Date: 2026-12-12
Subplan: [Ticket 14](../../plans/compiler-optimization-next/14-validate-semantic-wire-once.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-14.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-14.md), [opt14-shell-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-shell-scale.log), [opt14-attribution.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-attribution.log), [opt14-current-regression.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-current-regression.log).

## Problem and implemented change

Repeated exact shell, project-membership and generic-signature scans dominate real Universe validation. `telos-compiler-artifact/src/semantic/world.rs` introduces `StructuralValidationAuthority::V2Ordered` only after structural validation establishes strict order. Stable module's first key is project; binary-search that prefix for membership. Raw V2/V1 and standalone proof entry retain scans; other data/enum/generic fallback semantics unchanged. No additional heap allocation.

## Verification and measurements

Five-pair combined validation median 81.437791→31.109583 ms. All 425 shell lookups 0.889792→0.106959 ms. Eight rotating four-arm medians: scans 85.718375, signatures-only 84.980125, shells-only 31.995375, both 32.101896 ms. ~2.67x combined; shell lookup owns almost all real-work gain. Direct validation view excludes decode, outer V4 preamble and native import.

Exact present/absent owner and generic signature results, project membership, malformed shell ordering and one-byte-short rejection match scan. Ledger 3427124 bytes unchanged. 45 integration passes: hostile 11, callable analysis 32, module/query allocation 1 each.

Reproduce: `cargo test -p telos-compiler-artifact --lib invocation_signature_index_universe_debug -- --ignored --nocapture`; `cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test --test hostile_matrix_test --test query_allocation_test --test module_world_allocation_test`.

## Remaining gates

Remaining fallback families, mixed scoped admission and release. No second-pass validation proof or bypass.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
