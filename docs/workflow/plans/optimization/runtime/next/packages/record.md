# Package trial log

The [starting host record](start.txt), [comparison design](protocol.txt) and [end of timing](timing-end.txt) bracket the second campaign on the same M1 Pro. The three [recorded executable digests](analysis.txt) agree with [Ecom](../priority-0/analysis.txt). No Cargo build ran during this comparison. The timing and observer runs used independent scratch roots under `/tmp/telos-priority0.dHs34kJk/workloads`. The runner hashes guest inputs before and after each phase. Keep the working-copy caveat in [the first record](../priority-0/investigation.md#working-tree-and-build).

## What failed before execution

The [initial probes](pilot.jsonl) ran one supervised release invocation for each of five packages. Three passed. None of those first observations enters the paired comparison. Two failed before the benchmark timer.

| Package | Observed result | Disposition |
|---|---|---|
| [URI](../../../../../../../packages/uri/src/uri.telos#L473), original `parseURI64Bytes` | Exit 65. The first diagnostic points to [http.telos](../../../../../../../packages/uri/src/http.telos#L168), which prints a Result without a Display conformance. The full stderr contains four `type.generic.constraint_unsatisfied` and 208 `const.body-not-static` diagnostics. | No execution result. The same library admission precedes the larger URI size filters, so they were left unrun. Investigate const eligibility and formatting separately. |
| [Numerics](numerics.telos), mean and sample variance | Exit 65 while parsing [covariance.telos](../../../../../../../packages/numerics/src/statistics/covariance.telos#L2) near `NumericalRangeError`. Diagnostic `syntax.unrecognized_token`. | No execution result. The import context needs a parser or package compatibility investigation. The message alone cannot identify the responsible layer. |
| [URI codec localization](pilot-codec.jsonl), original dense UTF-8 encoder and percent-heavy decoder | A separate scratch package retained the exact `encoding`, `lexical` and `errors` files with a root exposing `encoding` and `errors`. Both attempts failed `compiler.executable.invalid`. Prototype 22 instruction 30 joined heights 5 and 7 in the [hexValue](../../../../../../../packages/uri/src/encoding.telos#L31) control flow. | The reduced image also failed before execution. Preserve the stack verifier and investigate lowering at the branch join. These two attempts were separate filters in the same localization pass. |

The initial [input hashes](time-start.json) predate the added [codec files](time-with-codec.json). The final [setup function](campaign.py) creates the separate codec copy up front for convenience. It leaves the measured packages untouched. The [timing inputs](time-pairs-before.json), [timing outputs](time-pairs-after.json), [counter inputs](count-start.json) and [histogram inputs](mix-start.json) distinguish source and derived artifacts. The digest of every successful consumer and provider is in [artifacts.csv](artifacts.csv).

## Correctness checks

1. [All three new consumers](tests.jsonl) selected and passed one `@test` each. Their separate `@bench` bodies call the same function at larger counts. Every successful timed invocation executes its own assertions.
2. [Original package tests](integration.jsonl) used `--tests` and an exact name fragment. Parse kernel's `testByteAndLiteralSuccessAndFailureOffsets` selected and passed one of eleven. State failed project resolution because its tests directory lacks the root `.telos` file. Slotmap's `reusedSlotInvalidatesStaleKey` selected zero tests despite exit zero. No credit for that result.
3. [The targeted rerun](targeted.jsonl) added only `expose .cells` in a temporary State test root. The runner reported the filter once in each of seven synthesized targets. All seven targets exposed the same case. Slotmap's explicit `--kind property` request failed because the target lacked a V2 test catalog. Its property remains unverified.
4. [Two separate consumers](isolated.jsonl) copied the unchanged [State cells test](../../../../../../../packages/state/tests/cells.telos) with its support directory and [Slotmap basic test](../../../../../../../packages/slotmap/tests/basic.telos) into independent library targets. `cellAliasesAndReentrantReplacement` and `generationalSlotMapOperations` each passed with exactly one selected. The latter is an ordinary example, distinct from the blocked property. The source hashes and commands are in the records.

The two scratch clients for the library tests do not claim certification of either original integration suite. No failing fixture, provider body, proof obligation or checker was edited in the repository.

## Sampling and comparability

[Longer runs](profile.py) use separate copies with a single loop bound replaced for each guest. The [scaled hashes](profiles-scaled.json) identify the changed sources. Captures used the unstripped [diagnostic link](../priority-0/symbols.txt) and [time margins](../priority-0/investigation.md#sampling-and-uncertainty). None of the six retained samples failed a margin check. Each compressed report has a JSON file with the matching name, exit status, registration, digest, exact command, stdout, stderr and margins. Both policies selected the same guest and provider artifacts within each scaled case.

| Row | Scale | Supervised | Unrestricted | Main-thread observations |
|---|---:|---|---|---|
| [Scan](profiles/scan/probe.telos) | 6,144 scans | [record](profiles/scan/sample-supervised.json) · [stacks](profiles/scan/sample-supervised.txt.gz) | [record](profiles/scan/sample-unrestricted.json) · [stacks](profiles/scan/sample-unrestricted.txt.gz) | [Symbols](profiles/scan/stack-symbols.csv) · [Partition](profiles/scan/stack-partition.csv) |
| [Cell](profiles/cell/probe.telos) | 393,216 replacements | [record](profiles/cell/sample-supervised.json) · [stacks](profiles/cell/sample-supervised.txt.gz) | [record](profiles/cell/sample-unrestricted.json) · [stacks](profiles/cell/sample-unrestricted.txt.gz) | [Symbols](profiles/cell/stack-symbols.csv) · [Partition](profiles/cell/stack-partition.csv) |
| [Slots](profiles/slots/probe.telos) | 8,192 cycles | [record](profiles/slots/sample-supervised.json) · [stacks](profiles/slots/sample-supervised.txt.gz) | [record](profiles/slots/sample-unrestricted.json) · [stacks](profiles/slots/sample-unrestricted.txt.gz) | [Symbols](profiles/slots/stack-symbols.csv) · [Partition](profiles/slots/stack-partition.csv) |

A longer loop changes the relative cost of setup, cache warming and collection. The profiles describe the scaled guests. Count reports and all paired timings use the original bounds. One-second macOS stack samples are subject to inlining, correlation and layout effects. Do not use an observed share as a speedup or multiply it by the small guest's median to claim exact savings.

## Replay

To analyze the retained data, copy the entire `next` folder elsewhere first. From the copied `packages` directory run the following. The sibling `priority-0` directory supplies the observer definitions, earlier registrations and profiles.

```sh
python3 -B analyze-packages.py
for row in scan cell slots; do
    python3 -B ../priority-0/stacks.py "profiles/$row"
done
python3 -B profile-summary.py
```

For a fresh benchmark run, start from the worktree root with a fresh scratch target. Build the three [release flavors](../priority-0/build.sh) as in [the first record](../priority-0/measurement-record.md#reproduction). Use an empty output folder with the `packages` scripts and the four top-level Telos inputs. Place the matching Ecom records in the sibling `priority-0` directory. Reuse prior records only when the binary hashes still match. The analyzer deliberately requires the corresponding Ecom campaign for each new build.

```sh
origin=docs/workflow/plans/optimization/runtime/next/packages
D="$(dirname "$CARGO_TARGET_DIR")/records/packages"
mkdir -p "$D"
cp "$origin"/*.py "$origin"/*.telos "$D/"
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
unset TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_STATE ARCHON_BENCH_CONTROL
python3 -B "$D/campaign.py" setup time
python3 -B "$D/campaign.py" pilot time uri64 scan cell slots stats
python3 -B "$D/campaign.py" pilot-codec time utf8 decode
python3 -B "$D/campaign.py" tests time scan cell slots
python3 -B "$D/campaign.py" aa time scan cell slots
python3 -B "$D/campaign.py" pairs time scan cell slots
for mode in count mix; do
    python3 -B "$D/campaign.py" setup "$mode"
    python3 -B "$D/campaign.py" "diagnostic-$mode" "$mode" scan cell slots
done
python3 -B "$D/package-tests.py"
python3 -B "$D/package-tests.py" --followup
python3 -B "$D/isolated.py"
```

After preparing the separate symbol-bearing executable as described in the [profiling instructions](../priority-0/measurement-record.md#recheck-the-existing-data-without-cargo), run `python3 -B "$D/profile.py"`. The delay is calibrated to this host. The tool retains failed captures and tries a measured delay if the time window was missed. Inspect every status and check case counts. A successful script exit on a discovery probe only confirms it was recorded.
