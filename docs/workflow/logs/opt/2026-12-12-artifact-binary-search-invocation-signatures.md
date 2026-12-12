# Semantic wire validation — binary search canonical invocation signatures

Date: 2026-12-12
Subplan: [Ticket 14](../../plans/compiler-optimization-next/14-validate-semantic-wire-once.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-14.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-14.md), [opt14-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-scale.log), [opt14-attribution.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-attribution.log), [opt14-current-regression.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt14-current-regression.log).

## Problem and implemented change

Behavioral invocation and rest capture repeatedly scan the signature table. `telos-compiler-artifact/src/semantic/world.rs::invocation_signature` uses binary search only after strict owner order/uniqueness checks. Other callable authority families and explicit prefix callbacks unchanged; test-only scan switch. No additional heap scratch.

## Verification and measurements

Initial five-pair isolated lookup-all medians (actual canonical keys): 64 rows 0.045875→0.018042 ms; 256 0.590250→0.095584; 1024 10.333→0.490708; 2953 61.564209→1.564125 (39.36x). Actual four-arm validation attribution: original 85.718375 ms vs signatures-only 84.980125 ms; isolated dense benchmark is not representative of invocation frequency. Do not claim a material whole-stage win from this slice alone.

Every actual signature key matched scan; exact ledger 3427124 bytes; one-byte-short error/charge parity. Combined 45 integration tests passed.

Reproduce: `cargo test -p telos-compiler-artifact --lib invocation_signature_index_universe_debug -- --ignored --nocapture`.

## Remaining gates

Mixed-project scoped callback parity, remaining fallback family searches, release. Ticket 14 proof/replay not implemented.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
