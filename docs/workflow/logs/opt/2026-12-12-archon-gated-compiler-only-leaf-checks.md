# Archon check — gated compiler-only leaf dependency routing

Date: 2026-12-12
Subplan: [Ticket 04](../../plans/compiler-optimization-next/04-check-dependencies-without-executable-freeze.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-04.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-04.md), [opt04-archon-final.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-archon-final.log), [opt04-archon-first.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-archon-first.log), [opt04-archon-reflection-fallback.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-archon-reflection-fallback.log).

## Problem and implemented change

Standalone check built all libraries through full freeze. `archon/src/{build,cli}.rs` and `archon/tests/vertical.rs` gate leaf-only ordinary standalone checks behind `TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS=1`. Whole dependency closure must consist of leaves; preserve full paths for development/unit tests, workspace, transitive closures and build/run. Distinct build/debug/compiler-only output and state profile. Only typed unsupported triggers full fallback; prevent compiler-only records from satisfying executable requests. Runtime-only ordinary declaration reflection no longer misclassified as executable attribute obligations; actual publications/configurations/plans/recipes/aliases/test entries/frameworks remain excluded.

## Verification and measurements

One pair, same debug binary/pinned Universe, isolated state, report-enabled.

| CLI operation | Wall ms | Freeze VM spans |
|---|---:|---:|
| Full cold check | 6569.610 | 1 |
| Compiler cold check | 3590.806 | 0 |
| Compiler warm check | 2342.608 | 0 |
| Check then run | 8515.811 | 2 |
| Run then check | 2364.077 | 0 |
| Run after check | 3854.875 | 0 |

Cold check 45.3% lower, 1.83x; warm full control absent. VM spans are freeze, not runtime execution. First two tests failed conservative reflection eligibility; final CLI test passed (27.26 s). Check-first creates only compiler projection; run creates full and prints app 3; recheck/second run preserve pointers and full bytes.

Reproduce: `cargo test -p archon --test vertical --features perf-observability experimental_compiler_only_check_preserves_full_dependency_generations -- --nocapture` with pinned Universe as required by fixture.

## Remaining gates

Default unchanged. Actual executable error and initializer-effect parity unproven; no transitive/diamond/workspace rollout, full-to-compiler reuse, concurrent build/check, corrupt prior, changed input, release or matched check-then-build total. Scoped baseline shim used.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
