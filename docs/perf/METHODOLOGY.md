# Performance measurement protocol

Measure first. The accepted strategy is
[TDR-0048](../decisions/accepted/0048-performance-strategy-measure-first-tiered-optimization.md).
The historical [instrument catalog](history/vm-optimization/instruments.md)
contains detailed traps and mechanisms; confirm that each still applies.

## 1. Define the experiment

Specify the unit and workload (cold process, warm compile, steady-state VM,
allocation, test feedback, artifact size, etc.). Separate build, bootstrap,
compile, runtime and validation costs; overlapping phases are not additive.
Pre-register correctness gates, sample count, controls, acceptable noise and
regression budget. Match baseline/candidate workloads and artifact freshness.

## 2. Identify the execution environment

Record Git SHA/dirty state, retained patch or committed revision, toolchain,
profile, target, optimization flags/features, host/CPU/OS, load conditions,
binary digest, artifact digest and cache policy. Build both arms before a
timing session. A counting/profiling build is not the timing build. Isolate
output paths and artifact state; do not refresh tracked artifacts accidentally.

## 3. Measure

Use fresh processes for cold results and a defined warmup/repetition protocol
for warm ones. Use balanced paired or randomized A/B scheduling. Reject a
contaminated session, rather than selecting convenient samples. Preserve raw
samples and failure statuses. On small effects report paired signs and
dispersion; a single best-of-N is not enough to establish a small gain.

Report wall time, user/system CPU or peak RSS only when actually collected.
Specify bytes vs KiB and whether peak, allocated, retained, or live memory.
For distributions state the statistic (median, p95 nearest-rank, etc.).
The historical scoreboard uses best-of-N; do not silently reinterpret it as
a median. A harness that skips, degrades, or returns success for missing
comparators is not sufficient correctness evidence.

## 4. Validate and decide

Gate on correct output and relevant focused tests, not exit status alone.
A candidate is a gain only against a comparable baseline, with meaningful
effect and explicit tradeoff review. Record negative, invalid, blocked and
inconclusive runs too. Never turn a runtime error into a latency result.
Recheck unaffected workload rows, code-size effects, allocation and memory.
No additive or multiplicative stacking of speedups from different sessions.

## 5. Publish

Use [the run template](templates/result.md). Preserve commands, metadata,
raw CSV/JSON, logs, reports and digests. The capture wrapper records command
wall time, not per-case measurements or peak RSS. It is not a contention
guard, correctness oracle, profiler or statistical harness. Use the
appropriate harness and retain its output alongside the capture. Review
the bundle for credentials, private source or environment secrets before
committing. Large profiles/binaries go in external or ignored storage with
a digest, retrieval details and reproduction instructions.
