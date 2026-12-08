# ACQ-027 verification evidence

Scope: dirty `feat/const-data` HEAD 89fa9338f45d5be29527602568db8453853e3abb; exact slice diff isolates these changes from earlier work. The initial regression failed at final guarded-head removal; retained trace demonstrates stale explicit-bucket observation. Final focused regression passed all eight incremental and eight cold analyses after targeted root-refresh correction. Final broader incremental suite 19/19, query policy 6/6, artifact manifest 1/1, generic conformance 4/4, and debug Archon build all passed. Tests ran with the existing debug target, `RUST_MIN_STACK=33554432`, `TELOS_TEST_FULL_TELOSC_PATH` pointing to the original Universe, and isolated `TELOS_UNIVERSE_ARTIFACT`/`TELOS_UNIVERSE_STATE`. No Universe regeneration in the worktree. The candidate adds only a session-local query kind; it has no portable encoding.

Commands from the worktree:

```sh
cargo check -p telos-semantic --features perf-observability -j 2
cargo test -p telos-semantic --test semantic --features perf-observability -j 2 ordinary_guarded_dispatch_observes_selector_candidate_emergence -- --nocapture
# Use the integration binary printed by Cargo for multiple filters:
<semantic-test-binary> semantic::incremental::combined_conformance semantic::incremental::derived_conformance semantic::incremental::algebraic_realization --test-threads=2
cargo test -p telos-semantic --lib --features perf-observability -j 2 artifact::query_policy::tests -- --nocapture
cargo test -p telos-semantic --lib --features perf-observability -j 2 artifact_manifest_covers_every_query_kind -- --nocapture
cargo test -p telos-semantic --lib --features perf-observability -j 2 generic_conformance_query_tests -- --nocapture
cargo build -p archon --features perf-observability -j 2
```

`before.sha256` and `after.sha256` record the exact debug binaries and identical Universe projection. Original debug binary cloned before rebuild as `archon.before-acq027-20261208`. Detailed Ecom comparison uses `scripts/archon_check_benchmark.py --cold-runs 1 --warm-runs 1 --perf-reports --perf-level detailed`, separate isolated state per arm, fresh process per check. The harness title says Release, but both binaries are DEBUG. No release rebuild or full feature-off qualification. No commit/push.

Matched Ecom smoke: baseline 32684.32/10425.27 ms, candidate 33055.04/10856.43 ms (cold/warm); +1.13%/+4.14%, single detailed debug samples, no speedup demonstrated. Both arms exit zero, existing proof/body work counts unchanged. `matched-counter-comparison.json` summarizes raw counters and live root metrics; metrics count root lifecycle events, not individual hashing operations. Warm is check-after-check. No statistical significance claim.
