# ACQ-025–026 evidence

Scope: dirty `feat/const-data`, HEAD 89fa9338f45d5be29527602568db8453853e3abb. `selected-slices.diff` isolates this session's edits from preexisting dirty source. All test commands use the existing debug target, `RUST_MIN_STACK=33554432`, and isolated `TELOS_UNIVERSE_ARTIFACT` / `TELOS_UNIVERSE_STATE`; `TELOS_TEST_FULL_TELOSC_PATH` points to the unchanged original artifact. `test-initial.log` records the corrected fixture assertion. `final-incremental-command-error.log` records a Cargo multi-filter CLI error; corrected by building `--no-run` then using libtest multi-filter directly.

- New ordinary-dispatch regression: 1/1 (six revisions with independent cold counterparts).
- First-slice focused suite: 84/87; all three failures reproduce in older 02:07 semantic test binary. Exact pre-slice test binary was not rebuilt.
- Final shared-match unit tests: 4/4; final incremental integration suite: 18/18; Archon debug build passed.
- Ecom `archon check`: isolated state-cold 33145.76 ms, state-warm 10445.34 ms, 2/2 exit 0; detailed observability, one sample each. Warm is check-after-check, not check-after-build (362 root body recomputes). The benchmark harness generically labels its report "Release" but this invocation used the DEBUG executable, as recorded by binary path and SHA. No matched baseline or statistical speedup claim. Conformance bucket reads 22924/9428, contributions examined 39516/13333, body recomputes 1181/362 (cold/warm).

Reproduction: `cargo test -p telos-semantic --lib --features perf-observability -j 2 generic_conformance_query_tests -- --nocapture`; build semantic integration with `cargo test -p telos-semantic --test semantic --features perf-observability -j 2 --no-run`, then run printed libtest executable with `semantic::incremental::combined_conformance semantic::incremental::derived_conformance semantic::incremental::algebraic_realization --test-threads=2`. `cargo build -p archon --features perf-observability -j 2`; `python3 scripts/archon_check_benchmark.py --binary "$CARGO_TARGET_DIR/debug/archon" --cold-runs 1 --warm-runs 1 --perf-reports --perf-level detailed --output <new-dir> examples/ecom/Archon.toml`.

Original Universe projection SHA unchanged throughout. No release rebuild, feature-off qualification, commits or pushes. Existing release and debug baseline preserved.
