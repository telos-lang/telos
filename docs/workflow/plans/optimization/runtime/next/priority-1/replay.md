# Reproduction and evidence

[Start state](start.txt) · [Pre-change files](inputs-before.csv) · [Final inputs](inputs-after.csv) · [Scoped patch](implementation.patch) · [Guest sources](guest-inputs.json) · [Design](protocol.md)

The checkout already contained unrelated changes. Neither the starting commit alone nor a newly checked-out branch identifies the measured inputs. Compare the file manifests. The patch is relative to the live pre-change resolver. It includes two tests and a shared fixture. Only its first hunk changes production execution.

## Read the saved results

From the worktree root, run the following. The first three commands regenerate small tables in this directory. The main verifier runs in a temporary copy. Python assertions must be enabled.

```sh
N=docs/workflow/plans/optimization/runtime/next
Q=$N/priority-1
python3 -B "$Q/observations.py"
python3 -B "$Q/analyze.py"
python3 -B "$Q/support.py"
python3 -B "$Q/validate.py" --live
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.excludesFile \
  GIT_CONFIG_VALUE_0="$PWD/$Q/unrelated-additions.txt" python3 -B "$N/verify.py" --live
```

The [unscoped replay](replay-check.txt) detected a change in the broad source inventory. All 3,398 frozen file hashes still matched the checkout, with [zero changed inputs](post-run-drift.csv). The [live inventory](live-audit.txt) contained 2,034 files. Exactly [17 additional untracked sample files](unrelated-additions.txt) under other documentation plans accounted for the difference. The last command above excludes only those paths from Git’s untracked file listing for one command. It writes no Git settings. The [scoped inventory](scoped-audit.txt) returns the original 2,017 files and [exact candidate digest](audit.txt). Preserve that digest when checking the recorded results. Later unrelated edits may require replay against the original inputs.

The verifier binds test results to the source hashes and benchmark observations to the build outputs. It compares the timing inventory with the registered Priority 0 guests and checks the retained sampler windows. The original diagnostic settings share one disposable executable. They have separate rows in [differential.jsonl](differential.jsonl). The [counter checks](observations.py) discard no sites. They ignore only elapsed GC nanoseconds and site ordering when comparing structured results. [Work counts](work.csv) are totals over five entries except for columns marked per invocation.

## Rebuild on macOS arm64

Use a fresh destination for evidence to avoid overwriting this campaign. The scripts resolve paths from their own location. Copy the script tree with its sibling Priority 0 and package inputs. The original [toolchain and host](start.txt) used an offline Cargo registry. The scratch path can affect native hashes. Each build within a pair must use the same source path. Reconstruct the earlier state only in the scratch copy. The following commands assume the worktree has the final patch and all other inputs match.

```sh
set -eu
N=docs/workflow/plans/optimization/runtime/next
W=$(mktemp -d /tmp/telos-priority1.XXXXXXXX)
mkdir -p "$W/bin" "$W/replay/priority-1"
cp -R "$N/priority-0" "$N/packages" "$W/replay/"
Q=$W/replay/priority-1
cp "$N/priority-1/"*.py "$N/priority-1/"*.sh "$Q/"
export CARGO_TARGET_DIR="$W/target" RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1
file=telos-core/src/typing/runtime_conformance.rs
python3 -B "$Q/freeze.py" "$W/source"
(cd "$W/source" && git apply --reverse -) < "$N/priority-1/implementation.patch"
cp "$W/source/$file" "$W/before.rs"
python3 -B "$Q/freeze.py" "$W/source" before
cmp "$N/priority-1/inputs-before.csv" "$Q/inputs-before.csv"
python3 -B "$Q/guests.py"
cmp "$N/priority-1/guest-inputs.json" "$Q/guest-inputs.json"
python3 -B "$Q/probe.py" "$W"
python3 -B "$Q/link.py" before > "$Q/link-before.txt" 2>&1 &
watcher=$!
sh "$Q/release.sh" before > "$Q/build-before.txt" 2>&1
wait "$watcher"
sh "$Q/checks.sh" before > "$Q/checks-before.txt" 2>&1
sh "$Q/build-probe.sh" > "$Q/build-probe.txt" 2>&1
python3 -B "$Q/run.py" differential probe > "$Q/differential-progress.txt" 2>&1
python3 -B "$Q/observations.py" > "$Q/differential-summary.txt"
sh "$Q/candidate.sh" > "$Q/candidate.txt" 2>&1
cmp "$N/priority-1/inputs-after.csv" "$Q/inputs-after.csv"
python3 -B "$Q/test-inputs.py" stage
sh "$Q/focused.sh" lib > "$Q/focused-lib.txt" 2>&1
sh "$Q/focused.sh" core > "$Q/focused-core.txt" 2>&1
python3 -B "$Q/test-inputs.py" remove
python3 -B "$Q/link.py" after > "$Q/link-after.txt" 2>&1 &
watcher=$!
sh "$Q/release.sh" after > "$Q/build-after.txt" 2>&1
wait "$watcher"
sh "$Q/checks.sh" after > "$Q/checks-after.txt" 2>&1
sh "$Q/benchmark.sh" main > "$Q/progress.txt" 2>&1
python3 -B "$Q/analyze.py"
python3 -B "$Q/profile.py" > "$Q/profile-progress.txt" 2>&1
sh "$Q/benchmark.sh" repeat generic cell fiscal slots enterprise stress > "$Q/repeat-progress.txt" 2>&1
python3 -B "$Q/analyze.py" > "$Q/analysis.txt"
python3 -B "$Q/support.py"
python3 -B "$Q/validate.py" --live
```

[Release commands](release.sh) select the ordinary optimized profile. [link.py](link.py) saves one native object per release during the final link, then relinks it with symbols. Those diagnostic binaries have different text sizes. They never supply a timing window. The [profiler](profile.py) uses the existing scanner with 6,144 repetitions and saves the result of each attempt. A start later than process exit minus the measured total and a finish earlier than the marker plus that total bound the sample on both sides. An excluded capture is evidence of a missed window, with no contribution to the profile tables.

The pilot used a prior executable on two rows only. [Its raw observations](pilot.jsonl) check the driver. The actual baseline guest checks overlapped a diagnostic build. Benchmarking is a separate serial stage. Process load and power status belong to [the host log](host.txt). [Scratch storage](scratch.txt) records the storage intervention during diagnosis. Thirty inactive Cargo objects were compressed and restored with the same digest and modification time. The temporary storage script ran from the scratch root. A fresh run with sufficient space can omit this step. The linker watcher initially saw the Archon library object during the second build. The actual retained object was the executable's `archon-ba70cbac553d40c6` as confirmed by its `archon/src/main.rs` dependency file. The replacement happened before relinking. The replay watcher now filters by that dependency. Both diagnostic links recorded a macOS deployment version warning from the same BLAKE3 archive. [Before](link-before.txt) and [after](link-after.txt) logs retain the exact relink commands, hashes and text sizes. The timing binaries come directly from Cargo.

## Test fixtures and failures

1. The [first library run](focused-lib-fixture.txt) passed six tests. Identity conversion in the new two-pool test failed before selection. A test-created registry lacks the compiled module's binding. The [original test](fixture-attempt.patch) supplied metadata pools alone. The corrected setup registers the actual entry with the stable owner. It also proves a valid projection before testing the malformed selector. [Project recovery](../../../../../../../telos-semantic/src/metadata/stable_identity.rs#L467) otherwise requires an exact artifact scope outside the Universe.
2. The [next run](primary-method-focused-lib.txt) reached selection. The [primary class body](primary-method-implementation.patch) provided a signature, so the test's supposed defining pool could not displace the local signature. The [semantic export test](../../../../../../../telos-semantic/src/artifact/export.rs#L12158) documents which declaration supplies an accepted definition. The final fixture uses an inherent implementation, asserts both preconditions and retains the pointer equality and evidence checks.
3. Only test setup changed in these corrections. The private test Universe refreshed on producer changes. The strict benchmark Universe stayed byte-identical. [External test includes](test-includes.txt) exist only to compile tests that embed repository fixtures. They are removed from scratch before the release build.
