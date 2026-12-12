# Package projection — move converged compiled program

Date: 2026-12-12
Subplan: [Ticket 13](../../plans/compiler-optimization-next/13-project-and-assemble-packages-once.md)
Status: STRUCTURAL_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-13.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-13.md), [opt13-parity-class.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-parity-class.log), [opt13-build.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-build.log), [opt13-module-function-parity.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-module-function-parity.log).

## Problem and implemented change

The converged projection cloned its owned `CompiledProgram` before assembling the container. In `telos-core/src/modules/package_artifact.rs`, return identity plus owned projection from `project_converged_package`; `build_container` consumes it and returns the compiled program by move. Existing assembly and validation ordering retained.

## Verification

Clone count at convergence 1→0. Original entry module BTreeMap node address survives transfer; byte-for-byte independently reassembled container and public writer identity/summary parity for documentation None/All. Focused production test passed (4.08 s). No isolated clone-time or allocation measurement; do not attribute the digest benchmark to this slice.

Reproduce: `cargo test -p telos-core --lib --features perf-observability converged_package_projection_preserves_bytes -- --nocapture`.

## Remaining gates

Clone timing and allocation measurement, full executable writer, retries and broader release. Initial module-function fixture encountered incompatible API declaration shape before assembly; documented class fixture passed. Scoped baseline shim used.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
