# Measurement protocol

## Terminology

Every `archon check` timing must name two independent dimensions:

- **Process state:** every CLI sample in this plan is a fresh process unless explicitly marked retained-session.
- **Compiler/package state:** state-cold means package-local `.telos` generations and target output are absent; state-warm means those on-disk generations are retained.

The legacy label “cold = delete `--target-dir`” is insufficient for local/workspace packages because `archon::build::package_state_dir` stores their compiler state beneath the package root.

## Canonical release harness

Use:

```sh
scripts/archon_check_benchmark.py \
  --cold-runs 3 \
  --warm-runs 5 \
  --output <evidence-dir> \
  <manifest>...
```

The harness copies each selected package and its path-dependency closure into a standalone temporary sandbox while preserving source-root `.telos` marker files. It never clears state in the developer worktree and does not copy the repository workspace manifest.

For every state-cold sample it:

1. removes only package-root `.telos` **state directories** for the copied package closure; source-root `.telos` marker files are preserved;
2. removes that package's benchmark target directory;
3. launches one new release `archon` process;
4. captures stdout, stderr, return code and wall time.

State-warm samples reuse the final cold sample's package-root state and target directory but still launch a new process.

Sandbox copying, cleanup, hashing and benchmark-result serialization are outside the timed region.

### Real-CLI attribution harness

Absolute latency qualification uses the normal observer-off release binary. Attribution uses a separate release build with `--features perf-observability`; do not mix those two roles.

An observability-enabled Archon exposes:

```text
--perf-report <FILE>
--perf-level summary|detailed|trace
--perf-run-id <ID>
```

The canonical package attribution invocation is:

```sh
scripts/archon_check_benchmark.py \
  --binary <observability-release-archon> \
  --cold-runs 1 \
  --warm-runs 1 \
  --perf-reports \
  --perf-level detailed \
  --output <evidence-dir> \
  <manifest>...
```

The harness writes one raw `telos-observability` JSON report per sample while retaining the same standalone sandbox and compiler-state semantics as the observer-off benchmark.

Use:

```sh
scripts/summarize_archon_perf.py <report.json> --output <report.md>
scripts/compare_archon_perf.py <evidence-dir> --output <evidence-dir>/OVERVIEW.md
```

The single-report summarizer computes overlap-safe exclusive phase time by subtracting the union of direct-child intervals, aggregates detailed query attribution rows by query kind, and separately reports the hottest module/entity rows. The comparison tool reports cross-package phase ownership, cold/warm capture counts, incremental-graph conversion cost, and query-family hotspots.

Detailed mode may add measurable overhead, especially when per-node distributions use timers. Therefore detailed reports identify ownership and scaling; they do not replace matched observer-off release timings for speedup certification.

## Required provenance

Every recorded dataset must include:

- Git ref and exact source commit;
- whether the developer worktree was dirty;
- exact `archon` SHA-256;
- exact Universe artifact SHA-256;
- host OS/architecture;
- Rust compiler version;
- manifest;
- command;
- return code;
- raw sample values;
- median, MAD, min and max.

If the binary was built from a dirty source state that is not reconstructible from the recorded Git ref, the dataset may be used for directional diagnosis but not final matched qualification.

## Workload matrix

### Root-cost workloads

Start with packages with no normal production dependency graph:

- `packages/cli`
- `packages/measure`
- `packages/weave-composable-api`

These are the preferred source-scaling probes because default library checking does not need their test-only `testkit` dependency.

### Dependency and workspace workloads

After root attribution is established:

- `packages/weave`
- `examples/ecom`
- one package with multiple admitted package artifacts.

### Canonical Universe

`packages/universe` is measured separately. Its `archon check` path calls the process-local canonical Universe bootstrap and does not represent the ordinary package check path.

## Required scenarios

For each representative workload, ultimately record:

| Scenario | State | Purpose |
|---|---|---|
| clean | process-fresh + state-cold | full release cost |
| exact no-op | process-fresh + state-warm | cross-process reuse |
| retained no-op | same process/session | in-memory incremental floor |
| body edit | warm prior + private body change | callable locality |
| signature edit | warm prior + public signature change | dependent fanout |
| import edit | warm prior + import change | module/DAG fanout |
| conformance edit | warm prior + impl/conformance change | proof authority fanout |
| dependency body edit | warm root + dependency implementation change | interface/value reuse |
| dependency interface edit | warm root + dependency public change | external invalidation |
| edit-revert | warm prior | deterministic recovery |

## Phase attribution

Normal release timing remains observer-off. A second instrumented release build must attribute at least:

```text
archon_check.total
  toolchain.load
    universe.file_read
    universe.container_validation
    universe.section_validation
    universe.relocation
    universe.publication
  project_resolution
  dependency_build
  graph_realization
  dependency_admission
  root.discovery_parse_interface
  root.link
  root.semantic
    query/provider families
    flow
    inference
    relation/proof
    conformance lookup
    substitution
    static evaluation
  root.executable_link_finalize
  root.query_freeze
  root.dependency_fingerprint_capture
  root.documentation_index
  root.incremental_graph_capture
```

Use existing `telos-observability` phases/counters and `LoadedUniverseArtifact::timings`. New phase spans are acceptable only when an existing boundary cannot express the owner.

## Interpretation rules

- “Warm” never implies incremental reuse by itself.
- Query “green” is not equivalent to provider-free reuse.
- Recomputed-equal is an early cutoff, not avoided work.
- A failed run is recorded but excluded from successful timing medians.
- First-run page-cache/thermal effects are reported, not silently discarded.
- Structural counter improvements are not converted into wall-time speedup estimates without matched measurements.
