# Probe workspace

Existing executable suites stay in their current source locations. This is
the workspace for hypotheses, experiment-specific source, command manifests
and disposable probes. Each new probe lives at probes/<stable-id>/ with a
PROBE.md copied from [the template](../templates/probe.md).

## Candidate backlog (not yet measured at current HEAD)

| ID | Probe | First evidence / correctness prerequisite |
|---|---|---|
| P-001 | Current cold/warm compiler and Universe artifact baseline | Compare fresh strict-valid artifact and source modes, verify equivalent output |
| P-002 | Runtime dispatch / Wren baseline | Rebuild current harness, verify exact output and comparator presence |
| P-003 | P7 runtime failure discriminator | Obtain successful execution or precise error before measuring |
| P-004 | Family/Method routes | Exact/bound/associated Family, proven vs checked sites, acquisition vs activation, route cardinality and generic specialization; fixture acceptance first |
| P-005 | Static evaluation | Cold/warm const evaluation, cache hits, generic/structural values and static Family materialization; verify identical static results |
| P-006 | Allocation / GC / fibers | Compare peak and retained memory separately, with correct workload result |
| P-007 | Artifact load, relocation and incremental invalidation | Freshness, source/artifact parity, changed-contribution and negative dependencies |
| P-008 | Test feedback | Distinguish Rust build, kernel/native/full VM, artifact refresh and test execution |
| P-009 | Numeric and collection workloads | Strict source acceptance, exactness/error checks, compare runtime and static paths separately |

IDs are local performance workspace identifiers, not implementation tickets.

## Existing harness catalog

Run from repository root. These are discovered executable sources/commands,
not newly tested benchmark results. Check prerequisites and current help first.

| Harness | Path / invocation |
|---|---|
| VM baseline | `benchmarks/vm/run.sh --skip-bench` (builds release CLI) |
| Criterion | `cargo bench -p telos-core --features benchmarks --bench vm_bench` |
| Paired VM A/B | `python3 benchmarks/vm/ab-guarded.py 12 quick --bin base=/path --bin probe=/path` |
| Wren comparator | `python3 benchmarks/vm/compare-wren.py for` (must provide working Wren binary) |
| Opcode attribution | [opcode-cost.py](../../../benchmarks/vm/opcode-cost.py) |
| Compiler/observability | [PERF003 scripts](../../../benchmarks/perf003/README.md) |
| P7 example | `cargo build --release -p telos-core --example perf_audit_p7`; see [historical commands](../runs/2026-10-19-perf003-p7/COMMANDS.md) |
| Universe characterization / compile cache | [core examples](../../../telos-core/examples/) |
| Math correctness workload | `benchmarks/math/run.sh --strict` (debug, not timing baseline) |
| Representation suite / stored records | [suite](../../../benchmarks/suites/representation.json), [results store](../../../benchmarks/results/README.md) |

## Capture a run

Use explicit argv after the separator. From root, for a quick non-benchmark
smoke check:

```sh
python3 docs/perf/tools/capture.py --id capture-smoke -- python3 -c 'print("ok")'
```

For an actual probe, substitute the verified binary and arguments. The tool
creates target/perf/workspace/<id>/, records command output and exit status,
and rejects reuse of the ID. Add harness-native samples and correctness
evidence before publishing to runs/. For commands requiring shell pipelines,
invoke an explicit script or shell (with reviewed arguments).

For explicit provenance of a prebuilt binary or artifact, add repeatable
`--input PATH` options before the separator. Retain any dirty source patch
separately. The capture tool hashes the tracked diff but does not save it
or hash untracked source contents. Timeout stops the direct command; a
probe that spawns detached children needs its own process-tree cleanup.
