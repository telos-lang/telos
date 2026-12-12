# Artifact query image — index portable structural evidence

Date: 2026-12-12
Subplan: [Ticket 09](../../plans/compiler-optimization-next/09-index-portable-query-evidence.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [README.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/README.md), [opt09-debug.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt09-debug.log), [opt09-extra.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt09-extra.log), [opt09-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt09-scale.log), [opt09-universe.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt09-universe.log).

## Problem and implemented change

Repeated stable-owner scans during portable query fingerprint validation/refresh. `telos-compiler-artifact/src/query.rs` introduces bounded `PortableStructuralIndexV4` scratch (8192 module-reference slots and 8192 row slots), exact sorted owner lookup across eight families, preserving the 12 locality families, ambiguity, first error and digest semantics. Batch paths select index; overflow uses original scan. No added cumulative heap allocation charge.

## Verification and measurements

Five alternating debug pairs.

| Evidence rows | Scan ms | Indexed ms |
|---:|---:|---:|
| 64 | 0.099791 | 0.078583 |
| 256 | 1.130709 | 0.355250 |
| 1024 | 15.340167 | 1.487208 |
| 4096 | 234.049458 | 6.899083 |
| Real Universe: 3870 evidence / 8742 roots | 111.453500 | 33.296542 |

Actual artifact 42,979,149 bytes; 3.35x real validation, 70.1% reduction. Re-encoded query image byte-identical. Three differential tests passed (missing/ambiguous evidence, foreign deferral, full callable/nested definition identity, nominal/alias collision); original allocation and portable fingerprint tests passed.

Reproduce: `cargo test -p telos-compiler-artifact --test round_trip_test indexed_structural_evidence`; repeat with `-- --ignored --nocapture`.

## Remaining gates

Overflow/fallback stress, full admission and release. Broader round-trip test run had 25 pass and 2 fail: V17 module payload item budget and schema assertion 41 vs 63. Neither invokes the indexed validation, but unchanged-baseline reproduction was not performed. Do not mark whole suite passing.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
