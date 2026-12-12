# Package artifacts — experimental compiler-only dependency product

Date: 2026-12-12
Subplan: [Ticket 04](../../plans/compiler-optimization-next/04-check-dependencies-without-executable-freeze.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-04.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-04.md), [opt04-core-discriminator.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-core-discriminator.log), [opt04-core-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-core-recheck.log), [opt04-core-baseline-failure.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt04-core-baseline-failure.log).

## Problem and implemented change

Ordinary dependency freeze produces executable products even for a semantic consumer. Explicit `FreezeCompilerPackageArtifact` output, shared compiler preparation, scoped verified intrinsics, certified wrappers, retained compiler projection/lowering, independent admission and separate compiler-only profile/configuration. Core changes in `telos-core/src/{toolchain/{plan,validate,execute},modules/{package_executable,canonical_artifact}}.rs`, observability and plan parity tests. Typed CompilerOnlyUnsupported for eligibility, not arbitrary error fallback. Exact cache hit; changed inputs cold-build. Framework, real attribute and test publication obligations excluded.

## Verification and measurements

Pinned Universe, one instrumented cold pair: full 1813.260 ms vs compiler-only 297.238 ms (6.10x). VM create 1465.046→0 ms; install 3.290→0, capture 3.872→0, executable validation 8.694→0, attachment 0.138→0. Compiler projection 15.014→15.514 ms; independent admission 51.065→49.741 ms. Artifact bytes 18788→16552. Final recheck 1927.916→308.500 ms (6.25x). Exact retained sections/digests, identity/module scope parity, independent admission, distinct profiles/pointers, exact reuse and full bytes preserved. Focused tests passed; debug only.

Reproduce: `TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" cargo test -p telos-core --test core --features perf-observability compiler_only_library_product_parity_and_cache_isolation -- --nocapture`.

## Remaining gates

Experimental only, not ticket completion. Actual bytecode emission diagnostics and initializer effects not equivalent/proven: full discriminator prints "keys loaded", compiler-only does not. Do not default-enable. Changed/corrupt prior, concurrent publication, source-denied/hostile, static/generic witnesses, full-to-compiler reuse, transitive demand, release. Baseline E0061 shim used.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
