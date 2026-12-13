# Archon release qualification

Both builds used the release profile with the observer disabled. The
[first build](release-build.txt) took 12m 40s. The [second](final-build.txt)
took 10m 32s and included the module provenance fixes. See its
[inputs](final-inputs.txt), [checksum](final-binary.sha256) and
[observer rejection](final-observer.txt). The executable path in the checksum
files is a build destination that later builds can overwrite.

| Binary SHA-256 prefix | Commands | Review |
|---|---|---|
| [021a9589d2b1](release-binary.sha256) | [First 82](release-matrix/samples.json) | [First review](review.txt) |
| [fd5085210de0](final-binary.sha256) | [Second 82](repeat-matrix/samples.json) | [Second review](repeat-review.txt) |

Run `python3 compare.py` and `python3 review.py repeat-matrix` here.
The [comparison](compare.txt) checks each binary against its own recorded
digest. Both matrices agree on source and edit inventories, toolchain
definition, Universe, command sequence, exits and dependency hashes. Only
the second records root output hashes. Its cold and warm checks wrote no
root artifact. All nine successful builds retained identical root bytes
through exact build, post-build check, edit, syntax failure and revert.
Standalone Testkit, Hypothesis and Measure matched Ecom's dependency bytes.

Each run recorded 64 successes, nine deliberate syntax rejections and nine
other exits of 65. The [initial runner](qualify-initial.py) expected exit 1
for syntax errors. The [current runner](qualify.py) checks for 65 and a
syntax diagnostic. All nine reversions passed. CLI and Weave report invalid
Tuple projections. Weave Composable API first reports too many type
arguments. The complete diagnostics for their cold checks, warm checks and
builds match the supplied reference cold checks after path normalization.

## Second build timings

Each cell gives one whole-process wall time in milliseconds, rounded to
the nearest millisecond. Every invocation includes startup, toolchain
loading, dependency work, the requested action and shutdown. These samples
cannot isolate a patch's effect or measure a retained client.

| Workload | Cold | Warm | Build | Exact build | After build | Edit | Revert |
|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | 6721 | 2727 | 4394 | 1933 | 1889 | 2717 | 1880 |
| control | 5623 | 1680 | 2258 | 1619 | 1639 | 1734 | 1638 |
| measure | 1574 | 1536 | 2218 | 977 | 947 | 1531 | 942 |
| testkit | 1171 | 1171 | 1685 | 904 | 892 | 1184 | 890 |
| hypothesis | 2806 | 1996 | 3123 | 1183 | 1150 | 2012 | 1148 |
| state | 1215 | 1158 | 1735 | 922 | 910 | 1184 | 904 |
| telos-parser | 2634 | 2577 | 5430 | 1272 | 1201 | 2561 | 1196 |
| semver | 1205 | 1154 | 1720 | 899 | 886 | 1162 | 903 |
| slotmap | 998 | 938 | 1213 | 843 | 839 | 949 | 838 |

Ecom and Measure changed function bodies. The control changed a value.
The other successful workloads appended a comment.

## 13 December continuation

The [third build](continuation-13/build.txt) finished in 9m 05s with the
[recorded inputs](continuation-13/inputs.txt). The [binary](continuation-13/binary.sha256)
starts with `8eb8aa31bdef` and [rejected the observer](continuation-13/observer.txt)
with exit 2. Its [matrix](continuation-13/matrix/samples.json) completed
all 82 commands. The [runner](continuation-13/run.txt) exited 1 for the
nine existing package failures. The [diagnostic review](continuation-13/review.txt)
matched all nine to the reference and confirmed the three standalone
dependency digests. The [comparison](continuation-13/compare.txt) also
verified matching root and dependency hashes for every command against the
second build. Reproduce it with `python3 continuation-13/compare.py`.

| Whole process ms | Cold | Warm | Build | Exact build | After build | Edit | Revert |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ecom | 6782 | 2733 | 4422 | 2014 | 1987 | 2906 | 2039 |
| Measure | 1657 | 1650 | 2381 | 1020 | 994 | 1632 | 1002 |

The CLI uses ordinary one-shot checks. This run covers the shared loader,
resolver and build changes. The retained owner has a separate
[debug qualification](../debug-2026-12-12/continuation/README.md).

## Enum replay and stability checks

The [fourth CLI build](retained-13/build.txt) took 10m 45s with the
[recorded inputs](retained-13/inputs.txt). Its [checksum](retained-13/binary.sha256)
starts with `47bec8feb55e` and the [observer flag](retained-13/observer.txt)
returned exit 2. The [runner](retained-13/run.txt) exited 1 after finishing
the [82 commands](retained-13/matrix/samples.json). The [review](retained-13/review.txt)
identified 64 successes, nine deliberate syntax failures and nine failures
matching the reference diagnostics for CLI, Weave and Weave Composable API.
All three standalone dependencies matched Ecom. The [comparison](retained-13/compare.txt)
confirmed the same outcomes, root bytes and dependency inventories as the
second binary. Reproduce it with `python3 retained-13/compare.py`.

| Whole process ms | Cold | Warm | Build | Exact build | After build | Edit | Revert |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ecom | 6877 | 2761 | 4450 | 1968 | 1913 | 2770 | 1911 |
| Measure | 1776 | 1713 | 2401 | 1030 | 1034 | 1689 | 1008 |

Rustfmt subsequently wrapped two expressions and removed one trailing
parameter comma in the new retained modules. The [reverse diff](retained-13/cli-source.patch)
describes the exact CLI inputs relative to the [formatted files](retained-13/in-process/formatted.sha256).
The tracked production diff digest stayed the same. The CLI does not
dispatch to the in-process owner.

## In-process release measurements

The [example build](retained-13/in-process/build.txt) used the release
profile without observability. Each process copied the four source trees,
manifests, toolchain definition and Universe into a new private directory.
The [runner](retained-13/in-process/run.py) verified the input hashes and
both edit digests against the fourth CLI matrix. It ran each package and
route twice, reversing the order in the second session. All [eight processes](retained-13/in-process/run.txt)
succeeded. Each made 17 checks, including four edit and revert cycles.

The ordinary arm opens a fresh project context and toolchain for every
request and drops them before stopping its timer. The retained arm pays
for the toolchain once, then times each StandaloneCheck call. Both arms
include resolution and output obligations. File edits, fixture creation,
process launch, printing and cleanup lie outside the request timers.
These copied sources do not exercise canonical framework receipt issuance.

| Median ms | Setup + first | Exact | First edit | Later edit | Edited exact | Revert |
|---|---:|---:|---:|---:|---:|---:|
| Ecom ordinary | 7533.55 | 2874.41 | 2895.42 | 2885.34 | 2929.69 | 2903.81 |
| Ecom retained | 8011.89 | 109.77 | 1210.93 | 694.95 | 110.97 | 695.16 |
| Measure ordinary | 1738.67 | 1579.91 | 1617.28 | 1596.68 | 1575.67 | 1567.49 |
| Measure retained | 1754.58 | 22.65 | 787.56 | 623.55 | 23.17 | 608.94 |

First requests and first edits have two samples each. Later edits have
six. The other columns each have eight. The [review](retained-13/in-process/review.txt)
reports medians, median absolute deviations, ranges and within-session
differences by cycle. The retained owner took another 104.87 ms to drop
on Ecom and 90.52 ms on Measure. Peak process RSS across the retained runs
was 1396.0–1399.5 MiB on Ecom and 960.2–980.4 MiB on Measure. Ordinary
peaks were 1453.4–1458.6 and 916.0–993.9 MiB. These totals include initial
admission. They cannot isolate the live size of a generation.

The [read comparison](retained-13/in-process/read-floor.py) extracts
the same_file helper from the formatted source. Two passes over the
definition and Universe read 85,959,008 bytes. The [isolated result](retained-13/in-process/read-floor.txt)
was 9.21 ms median across 20 warm samples. The timer excludes path
canonicalization, package scans, source discovery and analysis.
Do not subtract it from a different process's measurements.

The retained Ecom first request took longer in both sessions. Repeated
checks saved time in both, but the observed edits exceeded the proposed
250 ms and 110 ms review thresholds. The experiment has no IPC, independent
client timing, fresh process per request or tail-latency estimate.
It does not qualify a production worker.

From the optimization checkout, use the pinned release environment and
a new run directory to repeat the comparison. The [raw samples](retained-13/in-process/trials/samples.json)
include the source inventory. Preserve the original results.

```sh
export CARGO_TARGET_DIR="$RELEASE_TARGET"
I=docs/workflow/logs/opt/results/release-2026-12-12/retained-13/in-process
cargo build --offline --release -p archon --example retained_check
python3 "$I/run.py" "$CARGO_TARGET_DIR/release/examples/retained_check" rerun
python3 "$I/review.py" rerun
python3 "$I/read-floor.py"
```
