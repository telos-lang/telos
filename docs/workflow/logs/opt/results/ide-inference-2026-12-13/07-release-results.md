# Release results for edits that change a type hint

13 December 2026 · Apple silicon · Optimized telos-lsp over stdio

A quick edit in the small method returned the correct new hint in 142 ms
at the median, down from 310 ms. Semver fell from 413 to 251 ms. Both
still exceed the [proposed goal](02-interactive-plan.md) of 50 ms median
and 100 ms p95 for a small warm edit.

## Original server against the combined change

Values below are milliseconds. Each arm has 30 warm edits per fixture in
two fresh sessions. The p95 uses nearest rank. The last column compares
the two medians.

| Workspace and edit | Original median | Final median | Original p95 | Final p95 | Median reduction |
|---|---:|---:|---:|---:|---:|
| [One method](evidence/final/leaf.txt) | 309.71 | 141.75 | 325.20 | 147.73 | 54.2% |
| [Same method with 64 siblings](evidence/final/siblings.txt) | 340.53 | 167.74 | 359.25 | 196.38 | 50.7% |
| [Isolated Rational.gcd](evidence/final/rational.txt) | 344.48 | 173.46 | 364.61 | 233.59 | 49.65% |
| [Semver package, Version.of](evidence/final/semver.txt) | 412.89 | 251.03 | 465.50 | 345.09 | 39.2% |

The Rational file came from Measure. Only that file and a package marker
were present. Semver used the package root in a private copy of its source
closure. Workspace and edited-text hashes matched across arms. No nonempty
diagnostic notification occurred in these comparisons. Evidence includes
[all session summaries](evidence/summary.txt) and the JSON records next to
each linked result.

## What changed the timing

The baseline spent about 154 ms before announcing its semantic batch.
The combined server spent about 15 ms. Most of the change came from
scheduling. A separate paired comparison held scheduling fixed to measure
the effect of preserving unchanged signatures.

| Fixture | Scheduling only | With semantic reuse | Median saved |
|---|---:|---:|---:|
| [One method](evidence/reuse/leaf.txt) | 161.36 | 142.87 | 18.48 |
| [64 siblings](evidence/reuse/siblings.txt) | 187.60 | 168.82 | 18.79 |
| [Isolated Rational](evidence/reuse/rational.txt) | 198.91 | 173.91 | 25.00 |
| [Semver package](evidence/reuse/semver.txt) | 271.97 | 253.56 | 18.41 |

Each comparison has its own control runs. Differences use unrounded
samples. Repeated sessions varied. In the earlier scheduling experiment
the [Rational p95](evidence/queue/rational.txt) barely changed. The
measurements show a consistent median improvement, with less certainty
about tails. No speedup for the inference algorithm alone follows from
these timings.

## Where the remaining milliseconds go

| Final median | Send to batch start | Batch start to refresh | Refresh to answer |
|---|---:|---:|---:|
| One method | 14.92 | 126.94 | 0.19 |
| 64 siblings | 14.79 | 152.66 | 0.30 |
| Isolated Rational | 15.10 | 157.75 | 0.25 |
| Semver package | 15.49 | 235.53 | 0.28 |

These are client-observed event boundaries. The middle interval includes
semantic updates, publication and diagnostic processing. The medians of
the parts need not sum to the median total. Even eliminating the entire
remaining queue delay would leave the median above 100 ms on the leaf.
Profile the middle interval next.

## First use and sustained typing

| Final server | Open, two sessions | First edit, two sessions | Last edit of burst, two sessions |
|---|---:|---:|---:|
| One method | 986, 1023 | 140, 141 | 204, 204 |
| 64 siblings | 1048, 1045 | 167, 166 | 217, 219 |
| Isolated Rational | 1035, 1022 | 196, 200 | 233, 230 |
| Semver package | 2018, 1942 | 258, 244 | 333, 312 |

The burst sent ten edits about 5 ms apart. All eight final bursts returned
the expected last hint without a client error. One started three semantic
batches and cancelled two. The other seven started two and cancelled one.
Each baseline burst reported an error for an ordinary cancellation.
Across the paired final runs, process CPU time decreased on each fixture.
That measurement includes startup, every edit, the burst and shutdown.
Two bursts per fixture cannot establish behavior under sustained typing.

## Measurement boundary

The driver alternates an unannotated local between integer arithmetic and
a comparison. It starts the clock just before writing a full-document
didChange and stops on receipt of the visible-range answer after refresh.
It checks the label and position and verifies exact published text with a
separate call outside the timer. This tests the server response. An actual
editor may delay sending the edit, requesting hints or painting the result.
Open starts at didOpen after initialization. The first edit is excluded
from warm statistics. The burst starts its timer at the final edit.

The [build](evidence/final-build.txt) used the pinned toolchain, Cargo
release profile and ordinary server features. See the [implementation
record](05-implementation-and-verification.md) for commands. The
[summary checker](summary.py) matches the three executable hashes,
inventories, edits and labels across the experiments. All speed claims
here apply only to the measured server workloads.
