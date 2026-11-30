# Telos performance workspace

**Purpose:** the working home for performance measurement, optimization discovery,
reproducible experiments, accepted gains, regressions and raw evidence.
This is not a language specification or an implementation completion tracker.

## Start here

| File | Purpose |
|---|---|
| [STATE.md](STATE.md) | Current measurement coverage, historical anchors and gaps |
| [GAINS.md](GAINS.md) | Evidence-backed optimization ledger, including negative outcomes |
| [METHODOLOGY.md](METHODOLOGY.md) | Measurement, comparison and publication rules |
| [probes/README.md](probes/README.md) | Probe backlog, existing executables, how to write and run probes |
| [runs/README.md](runs/README.md) | Published run bundles and evidence organization |
| [templates/](templates/) | Reusable probe and result records |
| [tools/capture.py](tools/capture.py) | Command capture with revision, environment, output and exit status |
| [history/vm-optimization/README.md](history/vm-optimization/README.md) | Original July optimization campaign, cuts, findings and instruments |
| [tools/verify_migration.py](tools/verify_migration.py) | Raw evidence integrity and historical sample-accounting check |
| [tools/test_capture.py](tools/test_capture.py) | Non-benchmark capture smoke tests |
| [migration.json](migration.json) | Original locations and content hashes at migration |

## Ownership

- Executable shared workloads, Criterion suites and established runners remain
  in [benchmarks](../../benchmarks/) and [telos-core examples](../../telos-core/examples/).
- The structured benchmark store remains [benchmarks/results](../../benchmarks/results/README.md).
  Do not duplicate its run IDs or redefine its schema. Link its records from here.
- New experiment-specific source, patches and manifests may live under probes/<id>/.
  Promote reusable workloads to benchmarks/ when stable.
- Scratch output belongs under target/perf/workspace/<run-id>/; publish small,
  reproducible evidence bundles under runs/. Never overwrite a published run.
- Implementation plans and acceptance checkpoints remain under
  [PERF003](../implementation/PERF003-runtime-performance/) and the corresponding
  subsystem's implementation records. A performance measurement is not a
  correctness certification.

## Working loop

1. Select a missing baseline, suspected regression or measurable optimization.
2. Create a probe record using [the template](templates/probe.md), with a falsifiable
   hypothesis, exact workload, control, prediction, and correctness gate.
3. Build and identify binaries before measuring. Run the existing harness or
   capture the probe command with tools/capture.py. Preserve failures.
4. Publish a run with raw data, logs, exact commands, provenance, and analysis.
5. Update STATE and GAINS only with evidence; never replace old results in place.

Historical numbers are scoped to their original revision, host, build and
measurement method. An unmeasured current checkout is not implicitly as fast
as its best historical result.

## Workspace verification

From the repository root:

```sh
python3 docs/perf/tools/verify_migration.py
python3 docs/perf/tools/test_capture.py
```

The migration manifest also lists historical references that were already
unavailable in this checkout. They are retained as path text, not active links.
See [migration receipt](MIGRATION.md) for scope and verification.
