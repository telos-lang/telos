# Future execution and measurement runbook

[Decision](layout-decision.md) · [Patch prerequisites](layout-patches.md) · [Correctness matrix](runtime-correctness.md) · [Original protocol](priority-1/protocol.md)

These are future commands for an authorized run on macOS arm64 with the pinned Rust toolchain, Python 3.11 or later, offline dependencies and enough scratch space. The blocks will run separately from the worktree root in the same shell. Each gate will require review before the next block. No command will resume the [stopped wrapper](priority-1/stop.txt).

## Freeze Priority 1

The executor will save the current branch, permitted delta and versions. The same frozen source path will supply both release builds. The original [build path](priority-1/build-after.txt) is temporary. The commands below will only read it. Every new output will go to a fresh scratch root. The [guest constructor](priority-1/guests.py) writes under the parent of `CARGO_TARGET_DIR`. Its sibling directories must keep their names.

```sh
set -eu
cd /Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate
test "$(git branch --show-current)" = candidate/foundational-consolidation-20261216
N="$PWD/docs/workflow/plans/optimization/runtime/next"
P1=/tmp/telos-priority1.lU4ZNoWp
W=$(mktemp -d /tmp/telos-layout.XXXXXXXX)
Q="$W/replay/priority-1"
export N W Q CARGO_TARGET_DIR="$W/target"
export RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1
unset TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_STATE ARCHON_BENCH_CONTROL P1_IDENTITY PYTHONOPTIMIZE TELOS_LAYOUT_MODE TELOS_LAYOUT_OUTPUT
unset TELOS_CLASSIFIER_MODE TELOS_CLASSIFIER_OUTPUT
unset TELOS_TRIAL_MODE TELOS_TRIAL_OUTPUT TELOS_TRIAL_NAME
mkdir -p "$W/bin" "$Q" "$W/patches" "$W/tools"
printf '%s\n' "$W"
git rev-parse HEAD > "$W/revision.txt"
git status --short --branch > "$W/status.txt"
git diff HEAD -- telos-core/src/typing telos-core/src/modules telos-core/src/vm archon/src > "$W/preexisting.diff"
(rustc -Vv && cargo -V && python3 -V && sw_vers && df -h "$W") > "$W/host-start.txt"
cp -R "$N/priority-0" "$N/packages" "$W/replay/"
cp "$N/priority-1/"*.py "$N/priority-1/"*.sh "$Q/"
cp "$N/priority-1/artifacts.csv" "$W/reference.csv"
if test -d "$P1/source"; then
    (cd "$P1/source" && python3 -B "$Q/freeze.py" "$W/source")
else
    python3 -B "$Q/freeze.py" "$W/source"
fi
cmp "$N/priority-1/inputs-after.csv" "$Q/inputs-before.csv"
if test -d "$P1/guests"; then
    cp -R "$P1/guests" "$W/guests"
    PYTHONPATH="$Q" python3 -B - <<'PY'
import json
from guests import OUT, WORK, snapshot
(OUT/'guest-inputs.json').write_text(json.dumps(snapshot(WORK/'guests'), indent=2)+'\n')
PY
else
    python3 -B "$Q/guests.py"
fi
cmp "$N/priority-1/guest-inputs.json" "$Q/guest-inputs.json"
shasum -a 256 "$Q/"*.py "$Q/"*.sh "$W/reference.csv" > "$W/drivers.sha256"
```

A mismatch will stop historical comparison. No shared file will be restored or filtered out to force a match. The Priority 1 `candidate.sh`, `probe.py` and `validate.py --live` assume the earlier one-file experiment. They will stay out of the new campaign.

**New series if the inputs have drifted.** The owner will use fresh scratch paths, take both source and guests from one current revision plus its working changes and confirm that Priority 1 is present. Before applying any candidate, the owner will freeze all inputs, obtain a matching strict Universe, repeat admission and checked outputs, and save new baseline registrations, artifacts, locks, counters and profiles. The private validator will use that ledger for both arms in place of the historical references in `guests.py`, `observations.previous()` and the final artifact comparison. Any guest change will be reported explicitly. Old ratios will stay separate. Before promotion the implementer will repeat the focused checks and matched comparison on the [destination tree](runtime-correctness.md#destination-comparison).

## Independent observers

The implementer will save each future patch in `$W/patches` with `a/` and `b/` paths relative to the frozen Priority 1 root. These patches do not exist yet. `census.patch` will implement T1. `shadow.patch` will include the selected table, diagnostics and tests for T2. `candidate.patch` will contain only the production slice and tests from T3. Each patch will apply independently and have a reviewed file list and hash before use.

The proposed diagnostic interface will accept `TELOS_LAYOUT_MODE=census` for the exact trace and `cost` for calibrated timing. A separate `allocation` pass will attribute host requests. The shadow build will support `off`, `shadow` and `enabled`. Each diagnostic run will emit one `[layout-probe]` JSON summary with `mode`, `requests`, `hits`, `divergences`, `overflow` and references to the T1 ledger. The first three warmups will have separate totals. No diagnostic variable or observer will enter the release build. The counter driver will run in separate processes from the histogram and sampler.

```sh
prepare_layout_copy() (
    kind=$1
    dest="$W/$kind"
    mkdir "$dest"
    cp -R "$W/source" "$dest/source"
    cp "$Q/test-inputs.py" "$Q/focused.sh" "$dest/"
    shasum -a 256 "$W/patches/$kind.patch" > "$dest/patch.sha256"
    cd "$dest/source"
    git apply --check "$W/patches/$kind.patch"
    git apply "$W/patches/$kind.patch"
)
build_layout_observer() (
    kind=$1
    cd "$W/$kind/source"
    export CARGO_TARGET_DIR="$W/$kind/target" CARGO_INCREMENTAL=0
    cargo build --locked --offline --profile release-fast --jobs 2 -p archon \
        --bin archon --features runtime-bench-driver,runtime-counters
    cp "$CARGO_TARGET_DIR/release-fast/archon" "$W/bin/$kind"
    shasum -a 256 "$W/bin/$kind"
)
prepare_layout_copy census
build_layout_observer census > "$W/census/build.txt" 2>&1
```

The driver will use the existing [row definitions and command generator](priority-1/run.py) for all 14 guest/policy combinations. Each mode will get a fresh guest root. The layout observer will write [the event stream](layout-census.md#t13-record-enough-to-replay) under `TELOS_LAYOUT_OUTPUT` and finish its summary before process exit. Its top-level totals will cover measured entries only. Raw failures will survive a nonzero exit.

For the separate [pricing experiment](pricing-classification.md#future-command-sequence), the third argument `classifier` will select `TELOS_CLASSIFIER_MODE`, `TELOS_CLASSIFIER_OUTPUT` and one `[classifier-probe]` summary. That build will report measured calls for each caller, true answers at ordinary sites, valid records, mode, overflow and divergences. Each experiment will load only its own observer.

For [Priorities 4–8](runtime-trials.md#run-one-trial), the third argument `trial` will select a single instrumented mechanism by `TRIAL`. The driver will check the counts common to those experiments. Each owner will also reconcile the detailed records in that plan.

```sh
observe_runtime_rows() (
    PYTHONPATH="$Q" python3 -B - "$1" "$2" "${3:-layout}" <<'PY'
from run import ROWS, S, U, WORK, BENCH, MARKER, command, fresh, inventory, sha
from pathlib import Path
import csv, json, os, subprocess, sys
kind, mode, topic = sys.argv[1:]
assert topic in ('layout','classifier','trial')
trial = os.environ['TRIAL'] if topic == 'trial' else None
with (WORK/'reference.csv').open() as src:
    reference = {r['row']:r for r in csv.DictReader(src)}
assert reference.keys() == ROWS.keys()
tag = '['+topic+'-probe] '
prefix = 'TELOS_'+topic.upper()+'_'
binary = WORK/'bin'/kind
digest = sha(binary)
name = 'guests-'+kind+'-'+mode
root = fresh(name)
inventory(name+'-start', name)
for row in ROWS:
    for policy in (S, U):
        dest = WORK/kind/mode/row/policy
        dest.mkdir(parents=True)
        args = command(binary, root, row, 'bench')
        env = dict(os.environ, ARCHON_BENCH_CONTROL=policy)
        env[prefix+'MODE'], env[prefix+'OUTPUT'] = mode, str(dest)
        if trial:
            env[prefix+'NAME'] = trial
            (dest/'trial.txt').write_text(trial+'\n')
        assert sha(binary) == digest
        (dest/'command.json').write_text(json.dumps([digest, args, topic, policy, mode]))
        try:
            with (dest/'out').open('wb') as out, (dest/'err').open('wb') as err:
                p = subprocess.run(args, cwd=root, env=env, stdout=out, stderr=err, timeout=360)
        except subprocess.TimeoutExpired:
            (dest/'status').write_text('timeout')
            raise
        (dest/'status').write_text(str(p.returncode))
        p.check_returncode()
        stdout, stderr = (dest/'out').read_text(), (dest/'err').read_text()
        [(case, per, n, warm, total, ident)] = BENCH.findall(stdout)
        assert ROWS[row][1]+'()' in case and '1 passed, 0 failed' in stdout
        assert (n, warm) == ('5','3') and int(total)//5 == int(per)
        assert MARKER.findall(stderr) == [(policy,ident)]
        project = root/ROWS[row][0]
        [unit] = (project/'.telos/build/debug/dev').rglob('unit-lib-*.telosc')
        provider = ''
        if ROWS[row][0].startswith('consumers/'):
            [pkg] = (root/'packages'/Path(project).name/'.telos/build/debug').glob('*.telosc')
            provider = sha(pkg)
        observed = dict(test_id=ident, unit=sha(unit), lock=sha(project/'Archon.lock'),
                        provider=provider)
        (dest/'artifacts.json').write_text(json.dumps(observed))
        assert all(reference[row][k] == v for k,v in observed.items())
        def one(prefix):
            [obj] = [json.loads(line[len(prefix):]) for line in stderr.splitlines()
                     if line.startswith(prefix)]
            return obj
        counters = one('[runtime-counters-json] ')
        assert counters['iterations'] == int(n)
        probe = one(tag)
        assert probe['mode'] == mode and not probe['overflow'] and probe['divergences'] == 0
        if topic == 'layout':
            assert 0 <= probe['hits'] <= probe['requests']
            assert (probe['requests'] == 0) == (row == 'generic')
        elif topic == 'classifier':
            send = counters['vm']['send']
            ordinary = probe['empty_calls'] + probe['projected_calls']
            assert ordinary == send['environment_checks']
            assert probe['ordinary_true'] == send['environment_required']
            assert probe['calls'] == ordinary + probe['proxy_calls']
            assert 0 <= probe['valid_records'] <= probe['calls']
        else:
            assert trial and probe['trial'] == trial and probe['iterations'] == int(n)
            assert all(type(probe[k]) is int for k in ('events','eligible','applied'))
            assert 0 <= probe['applied'] <= probe['eligible'] <= probe['events']
            if mode not in ('enabled', 'allocation-enabled'):
                assert probe['applied'] == 0
assert sha(binary) == digest
inventory(name+'-end', name)
PY
)
observe_runtime_rows census census
observe_runtime_rows census cost
observe_runtime_rows census allocation
```

The measurement owner will retain command, exit or timeout, stdout, stderr, generation events, allocation and repetition tables. The driver will check registration ID, unit, lock and provider hashes against [the seven-row ledger](priority-1/artifacts.csv). For a new series the executor will freeze its replacement `reference.csv` before running the driver. G1 will also require the [worked replay and stream checks](layout-census.md#worked-replay), reconciliation with [work counts](priority-1/work.csv) and the [capacity and cost analysis](layout-patches.md#g1-choose-the-smallest-useful-outcome) with the fresh profiles below. If no option qualifies, execution will stop before the shadow build.

### Decode the census

The T1 measurement owner will implement `$W/tools/layout-report.py` in scratch alongside the observer. The following commands define its proposed interface. The decoder and the three observer modes do not exist in Priority 1. Hash the decoder before using it. The first command it runs will exercise the [synthetic cases](layout-census.md#worked-replay) without launching a guest.

```sh
shasum -a 256 "$W/tools/layout-report.py" > "$W/decoder.sha256"
python3 -B "$W/tools/layout-report.py" self-check > "$W/decoder-check.txt"
shasum -a 256 -c "$W/decoder.sha256"
python3 -B "$W/tools/layout-report.py" summarize \
    --events "$W/census/census" --cost "$W/census/cost" \
    --allocations "$W/census/allocation" --reference "$W/reference.csv" \
    --capacities 16,64,256 --byte-limit 262144 --out "$W/g1"
```

For each mode the decoder will require a complete manifest and the same 14 row and policy pairs. It will verify the output hashes, process status, phase counts and [accounting identities](layout-census.md#g1-reconcile-and-decide). Missing, duplicated or corrupt rows will return a nonzero status and leave the failed inputs intact. A valid report with zero eligible hits is a successful analysis. It will lead to a decision against storage.

The owner will retain `requests.csv`, `reuse.csv` and `costs.csv` in `$W/g1`. Record the estimated margin on scan and State, the most expensive denial, peak charge, unpriced outcomes and the [profile comparison](#other-diagnostic-builds). Explicitly choose empty, ordered, neither or insufficient evidence before preparing the shadow patch. The [classification trial](pricing-classification.md#t1-count-the-three-callers) will use its own checks and will skip this decoder.

### Other diagnostic builds

The following function will build each flavor separately from an identified tree. It will run serially with the other builds. G1 will use a Priority 1 sample. After G3 the candidate will receive equivalent sampling and histogram checks. These copies will never supply release times.

```sh
build_runtime_observers() (
    arm=$1
    cd "$2"
    export CARGO_TARGET_DIR="$W/observers-$arm"
    cargo build --locked --offline --release -p archon --bin archon \
        --features runtime-bench-driver,opcode-histogram
    cp "$CARGO_TARGET_DIR/release/archon" "$W/bin/$arm-histogram"
    CARGO_PROFILE_RELEASE_STRIP=none CARGO_PROFILE_RELEASE_DEBUG=1 \
        cargo build --locked --offline --release -p archon --bin archon --features runtime-bench-driver
    cp "$CARGO_TARGET_DIR/release/archon" "$W/bin/$arm-symbols"
    shasum -a 256 "$W/bin/$arm-histogram" "$W/bin/$arm-symbols"
)
build_runtime_observers before "$W/source" > "$W/observers-before.txt" 2>&1
```

The [sampling driver](priority-1/profile.py) handles only the long scanner. Before execution the measurement owner will extend a separate private copy using [the package scales](packages/record.md#sampling-and-comparability). The copy will use separate roots for 6,144 scans, 393,216 cell replacements, 8,192 slot cycles and unchanged 100,000-order stress. For each binary and policy it will launch the verified bench command, wait for the marker, record monotonic timestamps and use `sample "$pid" 1 1 -file "$capture"`. Both margins, `sample_start - (exit - guest_total)` and `marker + guest_total - sample_end`, must be positive. Failed attempts will remain labelled. The report will count each region once per main-thread stack and separate layout, classification and work outside both. The histogram pass will use the original seven scales and the [corrected labels](priority-0/labels.csv).

## Focused Rust checks

After G1 the shadow copy will be built and tested. The [existing runner](priority-1/focused.sh) expects a sibling `source` directory and private test Universe. The additional selectors below will require the new tests from the [matrix](runtime-correctness.md#mandatory-cases-for-layout-reuse). They will be run only after those tests exist.

```sh
check_layout_copy() (
    dest="$W/$1"
    export CARGO_TARGET_DIR="$dest/target"
    python3 -B "$dest/test-inputs.py" stage
    cmp "$N/priority-1/test-includes.txt" "$dest/test-includes.txt"
    sh "$dest/focused.sh" lib > "$dest/focused-lib.txt" 2>&1
    sh "$dest/focused.sh" core > "$dest/focused-core.txt" 2>&1
    (
        cd "$dest/source"
        export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
        export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
        export TELOS_UNIVERSE_ARTIFACT_STRICT=0 CARGO_INCREMENTAL=0
        cargo test --locked --offline -p telos-core --lib -- --test-threads=1 \
            layout_reuse_ exact_method_metadata_registration_is_idempotent_and_conflict_safe \
            bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends \
            universe_callable_metadata_can_be_rebound_on_demand_before_bulk_sweep \
            invoke_conditional_strict_subclass_override_uses_empty_evidence_environment \
            constrained_variant_instances_retain_distinct_runtime_witnesses \
            > "$dest/layout-lib.txt" 2>&1
        cargo test --locked --offline -p telos-core --test core -- --test-threads=1 \
            layout_reuse_ inherited_generic_reflection_runs_across_source_denied_packages \
            conditional_operator_decline_preserves_reflected_fallback \
            exact_trait_header_prerequisite_projects_and_executes_selected_witness \
            conditional_inherent_call_preserves_conformance_environment \
            owner_and_method_local_evidence_execute_together \
            explicit_super_evidence_survives_source_free_package_loading \
            source_free_typed_rest_routes_preserve_inherited_arms_and_layouts \
            > "$dest/layout-core.txt" 2>&1
    )
    python3 -B "$dest/test-inputs.py" remove
    grep -hE '^test .* \.\.\. ok$|^test result:' "$dest/"*.txt
)
prepare_layout_copy shadow
check_layout_copy shadow
build_layout_observer shadow > "$W/shadow/build.txt" 2>&1
observe_runtime_rows shadow off
observe_runtime_rows shadow shadow
```

The reviewer will check each intended test name against the output, including the [original library](priority-1/focused-lib.txt) and [integration](priority-1/focused-core.txt) names. A positive total alone cannot prove every substring matched. The fixture script scans the worktree's existing test files. The implementer will include any new external fixtures explicitly in the private test copy, keep a digest list and remove only those temporary copies before comparing manifests. Strict release inputs will remain unchanged.

After G2 the following commands will exercise the enabled copy, then the standalone candidate. If a single shadow comparison diverges, neither block will run.

```sh
observe_runtime_rows shadow enabled
prepare_layout_copy candidate
check_layout_copy candidate
build_runtime_observers after "$W/candidate/source" > "$W/observers-after.txt" 2>&1
```

The trial will require an off/shadow/enabled comparison of all 14 rows using the normalization rules in [`observations.py`](priority-1/observations.py). The impl owner will compare the enabled code with the extracted candidate, account for every omitted diagnostic and verify the predicted work changes before G3. During build work, the narrow failing fixture will suffice. Workspace, lint and release certification are outside this plan.

## Release builds and admission

Only G3 will authorize a release comparison. Both builds will use [`release.sh`](priority-1/release.sh), which builds `archon` with only `runtime-bench-driver`. The direct benchmark will keep normal supervision or the explicit opt-in [unrestricted benchmark mode](../../../../../../archon/src/cli.rs#L4418) for matching policies. There will be no new policy exemption.

```sh
shasum -a 256 -c "$W/drivers.sha256"
python3 -B "$Q/freeze.py" "$W/source" prebuild
cmp "$Q/inputs-before.csv" "$Q/inputs-prebuild.csv"
sh "$Q/release.sh" before > "$Q/build-before.txt" 2>&1
sh "$Q/checks.sh" before > "$Q/checks-before.txt" 2>&1
(cd "$W/source" && git apply --check "$W/patches/candidate.patch" && git apply "$W/patches/candidate.patch")
python3 -B "$Q/freeze.py" "$W/source" after
python3 -B "$Q/freeze.py" "$W/candidate/source" tested
cmp "$Q/inputs-after.csv" "$Q/inputs-tested.csv"
git apply --stat "$W/patches/candidate.patch"
sh "$Q/release.sh" after > "$Q/build-after.txt" 2>&1
sh "$Q/checks.sh" after > "$Q/checks-after.txt" 2>&1
shasum -a 256 "$W/bin/before" "$W/bin/after" > "$W/release.sha256"
```

The reviewer will compare both source manifests against the authorized patch paths, verify strict Universe and executable digests and retain the exact commands. [`checks.sh`](priority-1/checks.sh) runs full Ecom, tests and parity separately. A successful wrapper exit can include a failed full attempt.

* Each arm will require 81 retained Ecom tests and one each for scan, generic, cell and slots. All six assertion windows for fiscal, enterprise and stress will pass in the two policies. Registration, unit, lock and provider digests will match the reference per row. The parity project has separate expected units.
* The full 39-module attempt will be read from `full-before.jsonl` and `full-after.jsonl`. The known [Tuple validation failure](priority-0/investigation.md#failure-boundary) on both sides will leave only the matched 38-module results eligible. A new, asymmetric or changed failure will stop attribution. New admission will require a separate complete-library series.
* The reviewer will check the raw `test-*` and `parity-*` records against both binaries. No timeout, missing marker in a benchmark, unselected test, changed input or extra registration will count as success.

## Two quiet sessions

One process will supply one observation. The [direct timer](../../../../../../telos-core/src/modules/package_executable.rs#L2136) starts after three warmups and includes the nullary invocation adapter, including any receiver construction. It runs at least five iterations, with a minimum-window rule. The existing driver expects exactly five on these scales. The estimate is total nanoseconds divided by the actual five entries. A changed iteration count will invalidate the historical protocol.

| Row | Registered target | Work per invocation | Priority 1 qualifying visits, supervised / unrestricted |
|---|---|---:|---:|
| scan | `scanDigits` | 128 | 8,323 / 8,323 |
| generic | `genericDispatchControl` | 16,384 | 0 / 0 |
| cell | `replaceCell` | 4,096 | 4,103 / 4,103 |
| fiscal | `signedFiscalRoundingBatch` | 10,000 | 10,007 / 10,007 |
| slots | `churnSlots` | 256 | 9,754 / 9,753 |
| enterprise | `pricingEnterpriseBatch` | 10,000 | 20,000 / 20,000 |
| stress | `pricingStressBatch` | 100,000 | 200,000 / 200,000 |

Before launch the owner will record processor count, idle load, power source, thermal status, free disk, top processes and the first and last pair order. Sessions will require AC power, no reported thermal throttling, no concurrent builds, indexing jobs, allocation tools, profilers or other benchmark campaigns. Power transitions, throttling, known interference or a broken stage will disqualify the **whole session** for promotion. The record will retain all attempts and order splits. A quiet replacement will get a new directory and stage manifest. No individual outlier will be removed. New wrappers will be hashed and closed before launch. No live edits or automatic third stage.

Each session will start with two adjacent before/before pairs per row and policy. The reviewer will check the maximum absolute deviation of second/first from 1. Above 2% on any row, the seven-row session cannot resolve the control budget. The owner will pause before treatment and use the longer design below on a quieter host. The comparison will otherwise use ten adjacent matched pairs per row and policy, five in each order. Session two will reverse the initial arm and policy order.

```sh
record_runtime_host() (
    date -u
    uptime
    sysctl -n hw.logicalcpu
    pmset -g batt
    pmset -g therm
    ps -Ao pid,pcpu,comm | sort -nrk2 | head -20
)
run_runtime_stage() (
    shasum -a 256 -c "$W/drivers.sha256"
    shasum -a 256 -c "$W/release.sha256"
    record_runtime_host >> "$Q/stages.txt"
    python3 -B "$Q/run.py" "$@" > "$Q/$1-progress.txt" 2>&1
    record_runtime_host >> "$Q/stages.txt"
)
review_runtime_controls() (
    PYTHONPATH="$Q" python3 -B - "$1" <<'PY'
from observations import validated, ROWS, S, U
import sys
data = validated(sys.argv[1])
assert len(data) == 56 and all(e['arm'] == 'before' for e in data)
noisy = []
for row in ROWS:
    for policy in (S, U):
        events = [e for e in data if (e['row'], e['policy']) == (row, policy)]
        assert [(e['pair'], e['position']) for e in events] == [(1,1),(1,2),(2,1),(2,2)]
        ratios = [events[i+1]['ns']/events[i]['ns'] for i in (0,2)]
        print(row, policy, *ratios)
        if max(abs(r-1) for r in ratios) > 0.02:
            noisy.append((row, policy))
if noisy:
    raise SystemExit(f'Hold treatment for longer windows: {noisy}')
PY
)
run_runtime_stage aa aa --repeats 2
review_runtime_controls aa > "$Q/aa-review.txt"
```

After the A/A review, the first treatment block will run alone.

```sh
run_runtime_stage pairs pairs --repeats 10
python3 -B "$Q/analyze.py" > "$Q/main-analysis.txt"
```

The independent session will start after a fresh host check.

```sh
run_runtime_stage repeat-aa aa --repeats 2 --offset 1
review_runtime_controls repeat-aa > "$Q/repeat-aa-review.txt"
```

After its own A/A review, the second treatment and analysis will run.

```sh
run_runtime_stage repeat pairs --repeats 10 --offset 1
python3 -B "$Q/analyze.py" > "$Q/analysis.txt"
python3 -B "$Q/support.py" > "$Q/secondary.txt"
cmp "$N/priority-1/artifacts.csv" "$Q/artifacts.csv"
shasum -a 256 -c "$W/release.sha256"
```

[The driver](priority-1/run.py) records per-launch load, both streams, status, wall time, binary, test and artifact hashes. Each session should contain 56 A/A and 280 treatment processes. The owner will compare every start/end inventory with the post-parity inventory, and all binary hashes with the frozen arm. The [analysis](priority-1/analyze.py) will report arm medians, median matched after/before ratio, direction counts, extremes, order-specific medians and both A/A ratios. It will resample whole pairs 20,000 times for the 95% percentile interval, seed 20261229 in fixed row order. [Secondary estimates](priority-1/support.py) will retain both paired changes and ratios of separate medians. Neither report checks every admission or lifetime condition.

**Longer windows.** If variation obscures the 2% threshold, the owner will preregister a separate series before treatment. The new unit per arm will be a fixed block of five consecutive fresh processes per short guest and two for stress, with unchanged inputs, warmups and five measured entries each. The block mean will use summed measured time divided by summed entries. Five A/A block pairs and twenty balanced treatment block pairs per policy will run in each quiet session. Analysis will resample matched blocks. A separate driver and validator will check block order and sizes, since the originals hard-code two and ten pairs. No mixing of series, retrospective regrouping or substitution of the fastest process. A second noisy series will leave the speed decision inconclusive.

## Resource accounting

The measurement owner will use separate fresh roots for cold builds and cached loads. A diagnostic copy will place monotonic timestamps at launch, package resolution/check/compilation, artifact load, VM setup, registration, first `invoke_nullary_target` return, end of warmup and teardown. A first-result measurement will include the first direct call. No first-call time will be inferred from wall time minus the measured window. Paired cold and cached starts will follow the same order controls as warm runs.

| Quantity | Evidence and boundary |
|---|---|
| Warm guest time | Release direct entries only. Process wall time and the remainder outside the window will stay separate. |
| Host memory | `/usr/bin/time -l` maximum resident bytes and peak footprint per process, including preparation. A separate allocation trace will group allocation count, requested bytes, frees and live bytes by builder, key, table, recipe, receiver and environment stack. |
| Guest heap | Counter build totals per entry, descriptor and site, collections, live bytes before and after collection and any control termination. Retain GC time in raw data. No inference from host RSS to guest heap. |
| Preparation and retention | Installation, first composition, cold miss, fill, lookup, invalidation, drop, table capacity and unused bytes. Compare actual live bytes before fill, at plateau, after repeated replacement and after VM drop. Record bytecode, metadata and executable sizes separately. |
| Payback | With incremental setup cost `C` and positive saving `S` ns per invocation, report `ceil(max(0,C) / S)`. Include refill and invalidation per lifetime. Charge a lazy fill once, never in both setup and warm cost. No positive saving means no payback. Check the result against short CLI lifetimes and sustained use. |

Per-invocation service latency will require a separate sustained driver with timestamps and enough independent events for quantiles. No p95 or p99 claim will follow from five-entry window means.

## Decision rules

* Any semantic, provenance, controller, root, registration or artifact mismatch will reject the candidate, even on a fast primary. A missing witness or unexplained count will keep the gate open.
* A local change will target at least 3% improvement. Storage or representation changes will target **at least 10%** on the declared primary plus a repeatable gain on a second exposed workload. A workload-specific mechanism will also need a second scale and a different guest. Each required gain must exceed the corresponding A/A variation with the upper ratio interval below 1 in both quiet sessions. Each policy will have its own conclusion.
* A recurring slowdown over 2% on a control, any paired control interval wholly above 1, persistent memory increase above 5%, first-result regression above 3%, unbounded retirement or payback beyond the intended lifetime will block promotion pending explanation. The owner will drop the trial if the tradeoff persists. Unstable order splits will require a cleaner repeat, never a pooled speed claim.
* The handoff will state retain, narrow, reject or inconclusive per mechanism with raw paths, measured units, excluded evidence, residual failures and exact next gate. A structural reduction alone will receive structural credit. The [larger program goals](implementation.md#what-would-count-as-progress) will remain separate.
