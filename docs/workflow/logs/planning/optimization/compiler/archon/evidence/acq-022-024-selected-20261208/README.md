# Selected optimization slices: focused verification

Branch feat/const-data; dirty HEAD 89fa9338f45d5be29527602568db8453853e3abb. Existing changes are retained. `pre-edit-source.diff` captures the tracked pre-slice edits, `selected-slices.diff` isolates this work, and SHA-256 files record executable provenance. The Universe is unchanged. The 08:08 release binary is pre-slice; its independently initiated package matrix is not a measurement of this patch. Initial debug compilation overlapped early independent release samples for roughly 20 seconds; that compilation was interrupted. Do not use those overlapping release samples as a controlled benchmark.

Focused commands (from worktree):

```sh
export CARGO_TARGET_DIR="$HOME/telos-perf-targets/archon-perf-observability-debug"
export SCCACHE_CACHE_SIZE=1G RUSTC_WRAPPER=/opt/homebrew/bin/sccache
export RUST_MIN_STACK=33554432 TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc"
cargo test -p telos-semantic --lib --features perf-observability -j 2 callable_denotation_import_preserves_ordinals_and_commits_only_complete_records -- --nocapture
cargo test -p telos-core --test incremental --features perf-observability -j 2 semantic_freshness_probe_respects_producer_families_and_admission -- --nocapture
cargo test -p telos-core --test incremental --features perf-observability -j 2 dependency_change_classification_is_not_semantic_authority -- --nocapture
cargo test -p telos-core --test core --features perf-observability -j 2 package_incremental_reconstruction_matches_cold_across_edits -- --nocapture
cargo build -p archon --features perf-observability -j 2
```

All four focused tests and candidate build passed. The root-edit matrix script is a focused derivative of the existing state driver, with the same isolated closure, perf flags and root edit. It embeds the local repository path; adapt the two path constants for another checkout. Retain separate baseline/candidate outputs. No statistical or observer-off release certification from single detailed debug runs.

## Final gate and environment correction

All 17 incremental tests passed, then the expanded package parity test (default and experimental checks, valid/invalid edits) passed, and gated Archon debug build passed. The complete suite includes UIC-01, which regenerated the configured Universe projection and updated its current pointer; the later gated parity test therefore used the regenerated Universe. The earlier focused tests and both root-edit benchmark arms used the preserved original Universe. Restored the original projection byte-for-byte under state lock from the retained object, and set current debug pointer to its unique matching retained manifest. Original pointer had not been independently captured. The additional generation and index history remain; see universe-restoration.log. Future broad suites must override both TELOS_UNIVERSE_ARTIFACT and TELOS_UNIVERSE_STATE to isolated paths, or exclude UIC-01. Final debug SHA-256 is in debug-gated-candidate.sha256. The experimental measured executable is preserved separately as archon.experimental-prior-reuse-20261208. No final gated timing or release run.
