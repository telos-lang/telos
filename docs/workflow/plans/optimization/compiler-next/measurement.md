# Measuring the whole command

[Diagnosis](evidence.md) · [Targets](README.md#latency-targets) · [Order and owners](delivery.md)

Use [T0090](../../../tasks/open/opt.compile.qualification-baseline.md), [the Archon protocol](../compiler/archon/MEASUREMENT-PROTOCOL.md) and [the compiler verification matrix](../compiler/coordination/verification/README.md) as the baseline. Extend the existing harness and recorder where they cannot distinguish these cases. The debug observations in this directory help choose experiments. They do not satisfy the release gates.

## Establish comparable binaries and inputs

1. Pin baseline and candidate source trees and capture any relevant dirty patch. Record compiler and dependency revisions, toolchain and artifact digests, build features, profile, producer fingerprints, schema, host, architecture, RAM, CPU count, disk headroom, power mode and concurrent load. Use the pinned toolchain. Do not overwrite a shared binary or Universe during a matrix.
2. Prepare a normal release binary for numbers and a matched recording build for attribution. Keep separate Cargo target directories and run builds serially. Establish a compatible Universe for each producer in isolation. Require strict artifact freshness where configured. A CLI accepting a structurally valid file does not prove it is the same generation as the binary's embedded source. Compare embedded, installed and live-source modes separately. Keep Rust compilation, Universe generation, fixture setup and state resets outside the CLI clock.
3. Copy the complete path dependency closure including source markers and an explicit lockfile baseline. Keep standalone and workspace fixtures distinct. For workspace experiments include the workspace manifest, required members, selection settings and lock authority. Verify the resolver actually sees the intended graph. Avoid copying unrelated developer state. Restore each trial's isolated baseline before taking its paired measurement. A copied `packages/universe` has ordinary manifest authority under a compiler built elsewhere. Use a compiler bound to the disposable builtin root for the [full workspace control](workspace-evidence.md#scope-and-reproduction). A reduced graph needs a separate label.
4. Record wrapper path and resolved binary. Measure the user's normal launcher as a separate pair against a direct binary. Include a help/version control for launch overhead, classified separately from useful work. Never substitute that control for a check.
5. Run the baseline first. Keep reproducible semantic failures in a correctness register with their exit code and first diagnostic. Select a valid sibling fixture to isolate timing, and continue tracking the original failure. Never turn a failed or skipped case into a fast sample.

### Existing starting commands

From a pinned disposable checkout, provide `BASE` and `TRACE` as absolute Cargo target directories, and `OUT` as an empty evidence directory. Validate commands and features at the execution revision. The harness takes its toolchain from the checkout root. Use a checkout with the intended compatible `toolchain.toml` and Universe. Do not change the shared development artifact.

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_TARGET_DIR="$BASE" cargo build --release -p archon --bin archon --example retained_check
RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_TARGET_DIR="$BASE" cargo build --release -p telos-cli --bin telos
RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_TARGET_DIR="$TRACE" cargo build --release -p archon --bin archon --features perf-observability --example retained_check

python3 scripts/archon_check_benchmark.py --binary "$BASE/release/archon" \
  --cold-runs 5 --warm-runs 10 --output "$OUT/ordinary" \
  packages/cli/Archon.toml packages/measure/Archon.toml examples/ecom/Archon.toml

python3 scripts/archon_check_benchmark.py --binary "$TRACE/release/archon" \
  --cold-runs 1 --warm-runs 1 --perf-reports --perf-level detailed \
  --output "$OUT/attribution" packages/cli/Archon.toml packages/measure/Archon.toml

"$BASE/release/examples/retained_check" measure ordinary 1
"$BASE/release/examples/retained_check" measure retained 1
"$BASE/release/examples/retained_check" ecom ordinary 1
"$BASE/release/examples/retained_check" ecom retained 1

python3 scripts/ecom_check_state_matrix.py --binary "$TRACE/release/archon" \
  --output "$OUT/ecom-root"
python3 scripts/ecom_check_state_matrix.py --binary "$TRACE/release/archon" \
  --private-dependency-only --require-historical-restore --output "$OUT/ecom-private"
```

[archon_check_benchmark.py](../../../../../scripts/archon_check_benchmark.py) is a useful standalone check harness. It does not by itself produce a paired experiment, sample the service, edit a file or test the workspace path. Inspect the copied manifest closure and ensure each report came from a successful expected command. [The retained example](../../../../../archon/examples/retained_check.rs) measures one in-process sequence with a separate setup clock. Its ordinary arm reopens the project inside the same process. Its toolchain copy and compile-time repository path require the intended source checkout. Supplement its 20-round limit for history and rollover tests. Keep the real new-client experiment separate.

[The Ecom state matrix](../../../../../scripts/ecom_check_state_matrix.py) records detailed reports, generation pointers, artifact identities and isolated corruption and recovery scenarios. Its ordinary root edit changes `priceBatch(10000)` in `stress.telos`. Its private dependency edit changes the empty case of `Dimension.findExponent` in Measure. The retained example and [vertical test](../../../../../archon/tests/vertical.rs#L1878) instead change **only the first** of two matching conditions in `manufacturing.telos`. Match edits exactly before comparing paths. Keep the script's historical restoration assertions separate from the example's in-memory expectations. Revalidate its generation reader against the [manifest schema](../../../../../telos-core/src/incremental/manifest.rs#L14) when the format changes. Use a new output directory per run.

## Name the starting state

| Case | Process and package state | What it distinguishes |
|---|---|---|
| Fresh, no state | New process, empty package state and outputs in the copied closure, prebuilt Universe | Full check, including dependency work |
| Repeated check | Another process after a successful check only | Existing on-disk benefits without inventing a prior root generation |
| Post-build | Another process after a validated build or run of the exact target | Phase A eligibility, hit/miss and validation cost |
| In-process first, exact, edit, repeat, revert | Same owner and project, time setup separately | Reuse without transport, including first real edit |
| New client to cold, warm, then evicted service | New client for each case. Record daemon and per-project residency independently. | Startup, queue, IPC, validation, fallback and eviction |
| Workspace | One selected member, multiple selected members, exclusions, dev edges and all members | Global discovery, required DAG, selection and deterministic failures |
| Damaged or changed authority | Missing output, corrupted cache versus corrupted explicit input, stale producer, framework, options, mode or Universe | Repair versus required errors, miss cost and safe publication |

For cold state reset **package-root state directories** and target outputs in the sandbox. Never remove `src/.telos` or nested package markers. A warm OS page cache, a resident compiler and persisted artifacts are independent variables. Do not claim a cold disk unless controlled. Reuse state only within the intended edit sequence.

## Workload and edit matrix

| Workload | Cases and control |
|---|---|
| Tiny library plus separate binary and two-test control | Empty/no-output entry versus printing, unreachable sibling, one selected test versus both. Include a malformed sibling in a separately selected target. |
| `packages/cli` and `packages/measure` | Source-heavy library checks, iteration, inferred types, static algebra. Check the selected binary explicitly and record errors separately. Use the exact example edit and a second edit in the same file. |
| Selected members | [CLI, Measure, Semver and Telos Semantic](workspace-evidence.md). Separate the dependency build, early rejection, root failure and success. Compare named member, current directory and manifest routes. |
| Bare `archon check` | [All 26 members from the repository root](workspace.md#make-bare-archon-check-fast), then a passing graph of the same shape if the original fails. Count reached members, distinct inputs, edited roots and shared prerequisites. Include the complete request and compare it separately to one named member. |
| `examples/ecom` | Production graph, ordinary versus retained, first body edit, dependency edit, revert and additional edit after the revert. Verify the live manifest closure. |
| `packages/telos-semantic`, `packages/telos`, `packages/weave-composable-api` | Large source, façade fan-out and generated declarations. Pin the actual dependency graph. Qualify a successful baseline before using wall times. |
| Chain, diamond, wide graph | Jobs 1, 2, 4 and host default. Equal bytes with different aliases, missing leaf, failure order, lock contention and bounded memory. |
| `archon test` | Unit variant, integration overlay, source fixture, mixed workspace, filtered, no-run, explicit ID, history, shard and isolated subprocess. Check selected IDs and terminal counts. |
| Runs | Same executable and input under both launchers. No-output control, normal output and a real guest, plus a changed argument and dependency. |
| Dev | Inline, loose file, package and project. Valid and invalid input. Fresh compatible artifact, strict stale artifact and embedded source. Debug, release and unchecked where supported. |
| Pathological and growing | Nested loops, overload width, evidence depth, static-helper changes, deletion, cancellation and exhausted controls. Separate scaling from real latency gates. |

For each qualifying check compare a no-op, trailing comment, leading span shift, local literal change, same-length replacement with restored timestamp, inferred return change, public signature, import/re-export, conformance addition/removal, static helper change, private dependency implementation, public dependency surface, failed edit, recovery and revert. Include a second private edit after a trivia edit to expose deferred work. Hold the size of the change constant while varying unrelated modules. Then hold package size constant and vary the actual reader set. Change only one feature per discriminator. Use small cases for development and reserve the full matrix for promotion.

## Instrument without distorting the answer

[Archon's command span](../../../../../archon/src/cli.rs#L1123) surrounds dispatch. It starts after argument parsing and ends before report serialization and final diagnostic handling. It misses process startup and exit. [The recorder](../../../../../telos-observability/src/recorder.rs#L84) locks shared state for counters, spans, distributions and query events. The latter may allocate owned names and clone attribution. [Context propagation](../../../../../telos-observability/src/context.rs) uses thread-local state and explicit guards. [The Telos driver](../../../../../telos-cli/src/lib.rs) needs the same phase vocabulary and a separate opt-in recorder boundary. Do not assume it accepts Archon's report flags.

Use one outer monotonic clock immediately before spawn through drained stdout/stderr and exit. Record first diagnostic and final diagnostic, first guest or test entry, program completion and teardown. For a service measure client round trip and server duration independently and correlate by request ID. Do not subtract timestamps across unsynchronized processes. For concurrent phases use critical-path spans and the union of child intervals. Attribute unaccounted gaps. Report CPU, thread wait and elapsed time separately.

| Boundary | Minimum evidence to add or verify |
|---|---|
| Client, CLI and service | Parse, discover, select, lock, resolve, queue, transfer bytes, attach, retries, fallback reason, render, serialize, flush and teardown |
| Toolchain and artifacts | File reads and bytes, hashing, section validation, wire decode, semantic import, query relocation, executable validation, prefix consumption, unique identities, projection repair |
| Package graph | Ready/start/finish per node, waits, actual demand and fallback, capture, projection, encoding, writes, post-freeze reads, critical path and aggregate memory |
| Source and session | Lookups and absences, files read versus parsed, links, interface comparisons, delta size, checked bodies, pre-query work, invalidation reasons, scheduler copies and journal bytes |
| Proof and flow | Exact goal count versus requests, projections, negative reads, head instantiation, normalized requirements, transfer entries, probe count, solver rounds and budget outcome |
| Reuse | Requested, direct value, green without provider, evidence alone, acquired typed result, provider executed, executed-equal, executed-changed, blocked, retired, rejected and reason |
| Execution | Catalog load/selection, fresh VM count, topology, native binding, linkage, installation, initialization, first instruction, guest time, output and result persistence |

Record actual provider entry in its owner. [Semantic DB metrics](../../../../../telos-semantic/src/db/metrics.rs) and [incremental oracle executions](../../../../../telos-semantic/src/incremental/green.rs#L150) can overlap. Never add them as disjoint work. Record actual emitted modules at emission. An artifact containing a module proves neither emission nor cache reuse on this invocation.

### Make the recorder cheaper

* Compare normal release, recording-capable release without a report, summary, detailed and trace on identical inputs. Include report write and output separately. Measure clock reads, lock waits, events, labels allocated, peak buffer bytes and dropped events. Attribute the observer's own cost. Disable unrelated runtime counters and tracing for timing.
* Keep the compiled-out optional recorder free of clocks, formatting and context construction. [QueryMetrics](command-patches.md#account-for-two-independent-instrumentation-costs) has separate timing consumers in ordinary builds. When recording is compiled in but disabled, gate before constructing names, tags or timestamps. [PerfContext](../../../../../telos-observability/src/context.rs#L97) installs a child context even in its generic span helper. Check hot callers for work that survives the existing outer gates. Preserve nesting where an inner scope can observe it. Use stable numeric phase and query IDs for summary. Aggregate frequent counters locally per request and worker. Merge once at a defined boundary, preserving saturating totals, nesting and error outcomes.
* For detailed mode, buffer bounded event batches. Flush on task join and request completion, including cancellation and unwinding. Keep one request epoch, correlate parents across workers, cap high-cardinality attribution and count dropped detail explicitly. A lossy trace cannot certify exact provider counts. Preserve report schemas or version the change and update [summaries](../../../../../scripts/summarize_archon_perf.py) and [comparisons](../../../../../scripts/compare_archon_perf.py).
* Use balanced nested spans with known event totals, overlapping workers, cancellation and a short request following a long one. Verify no leaked tags or events, exactly one completion per span, correct ordering and unchanged diagnostics. Proposed median overhead goals are ≤1% for disabled recording in a capable binary and ≤5% in summary mode. Report absolute microseconds too. Never promote an implementation by speeding up only the instrumented build.

## How to decide

Run at least five successful samples per baseline configuration for diagnosis. For promotion use a pilot to estimate noise, predeclare the decision threshold and number of pairs, then alternate baseline/candidate and candidate/baseline with identical initial state. Start with ten independent matched pairs for large effects. Use at least 100 observations per interactive condition across independent process or service lifetimes for a p95 claim. Keep whole edit sequences together as the resampling unit. Publish raw observations, failure denominators, median, median absolute deviation, p95 when supported, paired ratios and a 95% interval resampled over independent pairs. Repeat a baseline against itself to size noise. Retain outliers and report load.

Proposed default decision rule for a performance change is a ≥10% median improvement on its declared primary workload or ≥20 ms saved on a short interactive path, with the paired interval excluding no improvement. Reject a confirmed >5% regression on another required command or >10% increase in peak memory unless a documented trade-off is approved. A smaller change can ship as a correctness repair or as an enabling step with separate justification. Call an uncertain comparison inconclusive. The absolute [latency targets](README.md) are distinct from this per-change threshold.

Also report per-client and total resident memory including workers, byte limits, history growth, evictions and reloads. Track the existing [provisional 2 GiB heavy-process envelope](../program/typing/ACCEPTANCE.md) and the [ARTF003 provisional goals](../compiler/coordination/verification/README.md) for provider-free prior validation and warm provider time. Show eligible and all-request hit rates, isolated and end-to-end times, and a mixed sequence with check, edit, check, test and run. Do not silently relax other owners' acceptance criteria.

Keep a compact manifest and result table in the owning evidence directory. Preserve raw paired data and failing diagnostics with the experiment. Record commit and patch identity, digests, entire argv and relevant environment, package closure, edit contents, process/worker/cache state, actual disposition, wall and phase times with units, CPU, peak and retained memory, provider counts, output and artifact comparisons. A failed parity check blocks rollout regardless of the speed result.
