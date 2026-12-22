# Verify the next edit-latency change

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. Related compiler and qualification work stays with [opt.runtime.observability-and-performance-qualification](../../../../tasks/open/opt.runtime.observability-and-performance-qualification.md).


[Roadmap](README.md) · Reproduction guide for future implementation

Use this guide for a new candidate. The commands below are prospective. The previous record (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/05-implementation-and-verification.md`) documents completed testing. Keep each new run in a fresh directory outside the archived evidence.

## Establish a trustworthy control

Work in `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization` on `perf/compiler-optimization`. The previous study used a modified checkout. A branch name and commit alone cannot reproduce it. The starting point for the next comparison is the combined server from December, including its shorter wait and unchanged-signature reuse.

The following setup assumes the recorded release executable still exists. Use one shell so the new run directory survives between steps. Stop on a failed identity check and locate the preserved binary, or establish a new pre-change baseline with its own provenance. Never rename a newly built candidate as the old control.

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/compiler-optimization
git status --short --branch
git rev-parse HEAD
N="$PWD/docs/workflow/logs/opt/results/ide-inference-2026-12-13"
(cd "$N" && shasum -a 256 --check --quiet SHA256SUMS)
export RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
export TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc"
DEBUG_TARGET="$HOME/telos-perf-targets/archon-perf-observability-debug"
RELEASE_TARGET="$HOME/telos-perf-targets/compiler-optimization-release"
RUN=$(mktemp -d "${TMPDIR:-/tmp}/telos-edit.XXXXXXXX")
mkdir "$RUN/bin"
cp -p "$RELEASE_TARGET/release/telos-lsp" "$RUN/bin/baseline"
printf '%s  %s\n' fda914555be2401ad3d55cb3b5a5d709dffda0c6a61fc0510a1bf67248f541d3 \
  "$RUN/bin/baseline" | shasum -a 256 --check
rustc -vV
cargo --version
```

Record the run path, binary hashes, source changes, toolchain, OS, machine, editor settings and fixture inventories. Preserve the control before rebuilding in the same Cargo target. Avoid simultaneous builds, profilers and other heavy work during release timing.

## Select the narrowest correctness check

Run only the group that covers the change. Run Cargo serially. Confirm at least one test ran for every intended filter. The repository groups semantic integration tests in one binary. The names below go to the Rust test runner after `--`.

```sh
export CARGO_TARGET_DIR="$DEBUG_TARGET"

# Signature identity, moved source and changed evidence
cargo test --offline -p telos-semantic --test semantic -- \
  unchanged_effective_signature_revalidates impl_body_only_edit_preserves_surface \
  unrelated_class_body_edit_reuses impl_return_annotation_and_member_addition_change \
  --test-threads=1

# Actual readers and parity under a sequence of edits
cargo test --offline -p telos-semantic --test semantic -- \
  a6_high_fanout_unused_provider_body_edit_has_no_external_semantic_recompute \
  a6_high_fanout_recomputes_exact_consumers_not_reverse_importers \
  cold_and_incremental_snapshots_have_presentation_parity_across_mutations \
  --test-threads=1

# Separate retained-package control with diagnostic counters
cargo test --offline -p telos-core --test core --features perf-observability \
  retained_body_edit_checks_only_the_changed_provider -- --nocapture --test-threads=1

# Publication, cancellation and protocol behavior
cargo test --offline -p telos-lsp --lib -- interactive_tests scan_publication_tests \
  publication_refresh stale_source_fails_closed --test-threads=1
cargo test --offline -p telos-lsp --test integration -- inlay_hint --test-threads=1
cargo test --offline -p telos-lsp --test analysis_status -- --test-threads=1
```

For module ownership, start with the two cases in [the publication plan](universe-publication.md). Place incremental marker tests in [workspace_session.rs](../../../../../../telos-modules/tests/workspace_session.rs). Keep URI round-trip tests in [universe_uri.rs](../../../../../../telos-modules/tests/universe_uri.rs). A URI round-trip by itself cannot reproduce the second-batch ownership defect.

## Compare against a fresh session after each edit

For a cold comparison, create an independent session with the same source closure, active overlays, product request and semantic authority. Apply the final texts directly. Compare stable logical identities, semantic types, diagnostics and source coordinates. Local allocation IDs and computation revisions may differ. Test allocation reuse separately within the same session.

| Revision | Expected observation |
|---|---|
| Initial open | Current source and correct original binding. Record setup latency separately. |
| First arithmetic change | Same type, current text. Count work even if no label changes. |
| Comparison | New Bool label at the binding. Unrelated readers retain valid observations. |
| Moved binding | Correct new range, no old-position label or diagnostic. |
| Explicit annotation or deletion | Correct absence of the inferred label. |
| Malformed intermediate state and repair | No stale precision. A valid edit recovers without restarting the server. |
| Imported signature or witness change | Revalidate the consumer even with unchanged consumer text. |
| Revert and burst | Final answer agrees with fresh analysis. Obsolete work never replaces a newer result. |

This table extends the current driver. Implement unchanged-label and expected-absence cases as separate tests. The existing driver waits for refresh and alternates labels, so it cannot establish correctness for a change that legitimately produces no refresh.

## Time a release candidate

Build the ordinary optimized server without diagnostic features. The pairing script (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/paired.sh`) expects two executables named baseline and candidate. Run from the repository root.

```sh
CARGO_TARGET_DIR="$RELEASE_TARGET" cargo build --offline --release -p telos-lsp --bin telos-lsp
cp -p "$RELEASE_TARGET/release/telos-lsp" "$RUN/bin/candidate"
shasum -a 256 "$RUN/bin/baseline" "$RUN/bin/candidate"
sh "$N/paired.sh" "$RUN/bin" "$RUN/paired"
python3 "$N/review.py" "$RUN/paired" leaf siblings rational semver
```

Use a new run directory if the build or any comparison fails. Verify the build succeeded before copying its output so a stale executable cannot stand in for a candidate.

The script runs baseline, candidate, candidate, baseline per fixture. Each process opens a document, performs 16 edits and sends a ten-edit burst. Excluding the first edit leaves 15 warm samples per session. Use nearest-rank p95. Keep per-session medians and individual slow samples. The burst timer starts at the final input. Whole-process CPU includes setup and shutdown.

The reviewer (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/review.py`) expects one observed batch start per warm edit and tolerates a historical cancellation error for baseline bursts. The new control should have no such errors. Inspect both arms. If scheduling changes the event sequence, preserve the original records and add a versioned reviewer that checks the new invariant. Do not discard difficult samples to satisfy the old event shape.

After a module correction, start with individual probes before adding packages to the paired set.

```sh
python3 "$N/hints.py" "$RUN/bin/candidate" measure "$RUN/measure.json" --rounds 1
python3 "$N/hints.py" "$RUN/bin/candidate" ecom "$RUN/ecom.json" --rounds 1
```

The driver supports `measure-src` and `ecom-src` as additional workspace roots. A passing pilot establishes eligibility for further testing. It cannot establish a p95. If the old server never produced an answer, report restored functionality and an absolute latency for the first working build. Establish that build as the control for future speed claims.

## Decision record for each candidate

Retain a short new Markdown report with the hypothesis, exact change, excluded cases, binary and source hashes, executed tests, raw data paths, phase timings and first unexpected result. Give the number of attempted edits and count each outcome. Distinguish a missing answer from a timeout, a wrong label from a stale one and a superseded edit from a completed edit. Define mutually exclusive final outcomes and report intermediate cancellations separately. Include both missing and unexpectedly present hints.

A correctness mismatch blocks the change. Investigate one concrete cause and preserve the shortest failing sequence. If a control variable drifted, mark the comparison inconclusive and rerun in a fresh directory. If only the instrumented counter improves, describe it as a reduction in work until an ordinary release comparison supports a latency claim. Report the [editor result](vscode-latency.md) independently.
