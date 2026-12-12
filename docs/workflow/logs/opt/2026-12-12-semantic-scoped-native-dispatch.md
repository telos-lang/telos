# Semantic checker — scoped native dispatch reuse

Date: 2026-12-12
Subplan: [Ticket 03](../../plans/compiler-optimization-next/03-share-native-dispatch-in-impl-and-trait-passes.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [README.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/README.md), [opt03-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt03-scale.log), [opt03-session-fresh.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt03-session-fresh.log), [opt03-session-indexed.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt03-session-indexed.log), [opt03-session-build.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt03-session-build.log), [opt03-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt03-recheck.log).

## Problem and implemented change

Repeated native registration in trait, conformance and initial body checking constructed equivalent dispatch tables. In `telos-semantic/src/checker/context.rs`, `session.rs` and `db/query.rs`, extend the signature cache into `NativeCheckingContextCache` / `NativeDispatchSnapshot` and use `new_with_scoped_native_dispatch`. Retain exact declaration-table and receiving-store identity, prefix counts, availability authority, binder replay and separate complete/incomplete contexts. No general session dispatch sharing.

## Verification and measurements

Five alternating debug context-construction pairs; 32 trait/conformance pairs in the instrumented production session. One production pair, not observer-off wall certification.

| Metric | Before | After |
|---|---:|---:|
| Context construction, 1 (ms) | 8.148292 | 7.469417 |
| Context construction, 32 (ms) | 277.860292 | 11.981375 |
| Context construction, 256 (ms) | 2268.984541 | 44.0725 |
| Production full native registrations | 65 | 3 |
| Trait/conformance reuse hits | 0/0 | 31/31 |
| Native construction span sum (ms) | 467.581 | 22.253 |
| Session recorder elapsed (ms) | 1235.129 | 753.805 |

51.48x isolated at 256; 95.4% fewer production registrations. Exact SIGNATURE_PRODUCTS lines matched. Binder, incomplete authority, availability invalidation and distinct store forks tested; later fork recheck passed.

Reproduce: `cargo test -p telos-semantic --lib --features perf-observability scoped_native_dispatch -- --ignored --nocapture`; `cargo test -p telos-semantic --test semantic-product-request --features perf-observability scoped_native_dispatch_session_work_counts -- --ignored --nocapture`; repeat production control with `TELOS_PERF_FRESH_NATIVE_DISPATCH=1`.

## Remaining gates

Initial inherent body discriminator, broader fork/phase parity, clean baseline, observer-off release and actual CLI latency. Semantic tests used the baseline shim described below.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
