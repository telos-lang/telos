> Historical proposal retained from the 2026-12-12 planning snapshot. The [current disposition](../../../../../../plans/optimization/compiler/incremental/21-requalify-the-intrinsic-registry-receipt.md) governs remaining work. Relative Markdown links have been adjusted for this location.

# 21 · Requalify the intrinsic registry for the current Universe

The worktree received an updated source pin during this audit. An isolated rebuild with that single change removed the baseline construction in all three control runs. Keep the qualification test and retire the pin change from the queue.

Discovery and verification only, 2026-12-12. [Debug controls, limits and ranking](../../../../../../plans/optimization/compiler/incremental/discovery-21-28.md). The audit made no production change.

## Original snapshot

[RuntimeIntrinsicRegistry::canonical](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L455) checks a thread-local artifact lease, then a process-wide `OnceLock`. Both [artifact admission](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L490) and [build_canonical](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L509) require the [pinned source](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L390). At capture the catalog matched, the source differed, and the first unscoped request built the full semantic baseline.

| Successful control | First caller | Registry ms | Nested baseline ms |
|---|---|---:|---:|
| Cold dependency build `c1` | [Semantic lowering](../../../../../../../../telos-core/src/modules/semantic_lowering.rs#L5406) | 1,313.35 | 1,283.61 |
| Warm fresh process `w1` | [Artifact validation](../../../../../../../../telos-core/src/artifact/validate.rs#L8195) | 1,056.19 | 1,044.28 |
| Standalone Measure `m1` | No initialization span | 0 | 0 |

Both recorded initializations selected `semantic-baseline`. A separate cold run `details` recorded 1,032.09 ms including 1,001.85 ms of baseline work. Count this once per affected process. The nested times bound the direct baseline work on the serial path. A later consumer could still force a build.

## Why this pair qualifies for a differential test

| Source identity | Digest |
|---|---|
| Original `VERIFIED_REGISTRY_SOURCE` | `546c15de12b49a4e787e695684dd7e35c66c0ccfc11294ac41d4f60d391c564c` |
| Provider, artifact provenance and refreshed pin | `d5cc89d3abb4b9271bcb50472c9264ff3d6b46c12b7dce5dc626f23a5b19bdd5` |

The second value identifies source content inside the receipt. The container has a separate file hash. In `authority`, before the existing source rejection, the probe compared `verified_host_projection()` with `from_catalog_and_signatures` on the admitted image. It repeated the comparison against `baseline.base_callable_signatures` on fallback. The live provider catalog matched. All 14 image checks agreed on compatibility source and catalog. All 14 comparisons and the baseline comparison had 51 entries in each map and exact equality of both `by_callable` and `by_native_key`. These were repeated checks of one source identity. No pin or admission decision changed in that run.

The registry exposes these two maps. Their equality covers callable identity including typed locals and the binding values including operation, supported shapes and domain representation. It establishes the result for this pair only. A count of 51 alone would miss a swapped ordinal.

## Refreshed receipt

The only live change to the registry module was the [source constant](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L390). Copying that file into the original isolated build, with the extra timers removed, let the existing scopes in [freeze_full_package](../../../../../../../../telos-core/src/modules/package_executable.rs#L457) and [admit_package_set_with_target](../../../../../../../../telos-core/src/modules/package_executable.rs#L835) use their qualified path. The lease returns before the initialization span starts.

The successful cold run `r1` and two fresh warm processes `rw1` and `rw2` all recorded zero registry initialization and zero canonical baseline build spans across the entire command. Warm admission totals fell from 2,966.60 and 2,955.08 ms to 1,938.67 and 1,955.81 ms. No later consumer rebuilt the baseline in these runs. The observations do not certify artifact parity or a fixed startup speedup.

## Regression and future receipt changes

1. Strengthen [verified_registry_projection_matches_complete_canonical_baseline](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L720) first. On a mismatch the current test can compare the fallback with its own reference and require rejection. Add a qualification fixture that explicitly constructs the host projection and compares both maps against the fresh baseline and an independently admitted image. Require the intended pair to take the fast path.
2. Recompute source and catalog on the implementation checkout. On future drift, refresh the exact receipt only after that fixture passes. If the old pair still has a support obligation, retain it only with its own qualification fixture. Keep [shape, exact selector, local ordinal and collision checks](../../../../../../../../telos-semantic/src/runtime_intrinsic.rs#L530). Host data remains authoritative. Every artifact lease still requires matching provenance, compatibility and both maps.
3. In separate processes test live, embedded and source-denied loading, nested leases and restoration after failure. Change one source byte, catalog byte, typed local and signature independently. Require the original rejection or fallback, diagnostics and first failing phase. Never read forbidden source to obtain a receipt. Compare lowered intrinsics, validated artifacts, dependency observations and budget outcomes with forced reference construction.
4. Repeat cold and warm controls. Require zero registry-induced baseline builds for the qualified pair, record all later baseline builds, and compare whole-command time with reporting disabled. Rerun the full application after its independent lowering failure is resolved. Reject the change on any authority difference or a displaced build that removes the benefit.
