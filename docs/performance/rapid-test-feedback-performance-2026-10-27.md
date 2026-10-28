# Rapid test feedback performance report

Date: 2026-10-27

## Finding

For one full-Universe core test, a strict-valid `universe.telosc` artifact reduced test execution from 175.42 seconds to a median of 3.34 seconds. Median command wall time fell from 175.84 seconds to 3.84 seconds, a 45.8× improvement for this case. A fresh artifact build took 144.75 seconds; including one artifact test, setup plus test took 148.59 seconds, 27.25 seconds less than one source-mode run.

The artifact helps core tests that create a full VM. It does not accelerate tests in `phalcom-semantic`, which run through the semantic crate without bootstrapping a core VM. Focused semantic filters were already quick once the current crate had compiled.

## Setup

- Checkout: `main` at `2f3b60886`; the working tree had extensive existing changes, including the semantic and core sources, Cargo configuration, and `artifacts/universe.telosc`.
- Host: macOS on ARM64, 8 logical CPUs.
- Toolchain: `rustc 1.99.0-nightly (1a98b1e13 2026-08-07)` and matching Cargo nightly.
- Commands used the test profile and `RUSTFLAGS=''`, consistent with the repository's focused-test examples.
- The checked-in artifact was about 30 MiB. Strict loading rejected it because its state manifest had a different compiler producer fingerprint. The failure occurred before the test program ran. I left that artifact and `packages/universe/.telos` unchanged.
- For the valid comparison, I built a fresh artifact and state manifest under `/tmp/phalcom-universe-perf.9oZtIG`. Strict artifact validation passed there.

The cold build reported `Cold(Forced)`, 177 source modules added and 177 executable modules rebuilt. Total command wall time was 144.75 seconds. The build's reported phase times were parse 75.84 ms, link 124.08 s, semantic 123.82 s, lower 3.55 s, encode 9.75 s, and validate 3.08 s. Link and semantic phase times overlap and should not be summed as total wall time.

## Timed results

| Run | Scope | Result | Test time | Command wall time |
|---|---|---:|---:|---:|
| Checked-in artifact, strict mode | One core ADT test | Rejected: producer fingerprint mismatch | 4.08 s to failure | 25.80 s, including 21.48 s compilation |
| Source mode | Same core ADT test | 1 passed | 175.42 s | 175.84 s |
| Fresh artifact, sample 1 | Same core ADT test | 1 passed | 3.34 s | 4.14 s |
| Fresh artifact, sample 2 | Same core ADT test | 1 passed | 3.38 s | 3.84 s |
| Fresh artifact, sample 3 | Same core ADT test | 1 passed | 3.12 s | 3.30 s |
| Semantic API-surface filter | 5 tests | 5 passed | 3.78 s | 22.20 s, including 18.35 s compilation |
| Semantic incremental DB filter | 14 tests | 14 passed | 0.00 s reported | 0.27 s |
| Compiler-artifact presentation target | 13 tests | 13 passed | 0.00 s reported | 1.05 s, including 0.98 s compilation |

The core test was `adt_run_01_singleton_execution_and_variant_identity`. It creates a full VM and runs a small source program. The three artifact runs were separate Cargo invocations, so each loaded and validated the artifact in a new test process.

The semantic commands were `cargo test -p phalcom-semantic --test semantic api_surface` and `cargo test -p phalcom-semantic --test semantic incremental::db`. The cross-layer codec command was `cargo test -p phalcom-compiler-artifact --test presentation_test`.

## What the measurements show

1. A valid artifact removes most of the per-process source-Universe bootstrap cost for this core test: median test time was 3.34 seconds versus 175.42 seconds. The result is about 52.5× faster inside the test harness.
2. Artifact preparation is expensive but pays back quickly for full-VM test loops. The measured 144.75-second cold build is less than the 172.08 seconds saved by one source-versus-artifact test run. Later matching core runs save about 172 seconds each in this example.
3. Semantic-only work should use `phalcom-semantic` filters. The artifact does not participate in those tests. The first API-surface command paid 18.35 seconds to compile the changed crate; a warm 14-test incremental filter took 0.27 seconds end to end.
4. The artifact does not remove Rust compilation. The first core command also spent 21.48 seconds compiling the current core target before the strict freshness failure.
5. Freshness must be visible in the agent loop. The repository config allows a stale artifact to be rebuilt in place unless strict mode is enabled. A focused core test can therefore hide a large refresh cost and alter the tracked artifact. Use strict mode for feedback runs, then rebuild deliberately in an isolated path or at a planned artifact refresh point.

## Recommended fix-and-test loop

For a semantic-only change, select the narrow semantic module filter:

```
RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic api_surface
RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic incremental::db
```

For core tests that do not need source-authored Universe behavior, use the lowest VM bootstrap tier that covers the assertion (`kernel_vm()` or `native_vm()`). Those tests avoid both source compilation and artifact loading.

For a compiler or runtime change that needs full-Universe behavior, first make an artifact from the current checkout in temporary storage:

```
PERF_DIR=$(mktemp -d /tmp/phalcom-universe-perf.XXXXXX)
PHALCOM_UNIVERSE_ARTIFACT='' RUSTFLAGS='' cargo run -p telos-cli -- universe build --state "$PERF_DIR/state" --output "$PERF_DIR/universe.telosc" --fresh --explain
PHALCOM_UNIVERSE_ARTIFACT="$PERF_DIR/universe.telosc" \
PHALCOM_UNIVERSE_STATE="$PERF_DIR/state" \
PHALCOM_UNIVERSE_ARTIFACT_STRICT=1 RUSTFLAGS='' \
cargo test -p phalcom-core --test core <focused-filter>
```

Keep the filter narrow while fixing the issue. Refresh the artifact once when the changes require it, not as part of every semantic-only test. The checked-in artifact's current producer mismatch means the default path is not strict-valid for this checkout.

## Limits

This is a focused workstation measurement, not a suite benchmark or release certification. It uses one source-mode sample and three artifact-mode samples for one core test. A separate release-profile `rustc` process was visible during part of the source run, so treat the absolute times as local observations. The relative difference is large, but a broader controlled run would be needed for a stable suite-level estimate.

Full workspace tests, Clippy, and release checks were not run. No Rust source, fixtures, the tracked Universe artifact, or the existing Universe state were changed by this measurement. The report is the only repository file added.
