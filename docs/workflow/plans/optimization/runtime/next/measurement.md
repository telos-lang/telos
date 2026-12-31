# How to measure faster guest execution

For the first campaign see [measurements](priority-0/README.md), [probe definitions](priority-0/measurement-record.md) and [package scope](priority-0/investigation.md). The protocol below also covers future experiments.

Start with a release profile of one fixed candidate snapshot. Run an unrestricted guest and the supported Archon benchmark on the same admitted workload. Optimize whatever dominates each. Never report the difference between those policies as a patch speedup.

## Why the distinction matters

[Archon bench](../../../../../../archon/src/cli.rs#L7017) selects V2 registrations for `--lib`. [Execution](../../../../../../archon/src/cli.rs#L6466) calls `run_v2_direct_target`. Direct VM calls and the [child entry](../../../../../../archon/src/cli.rs#L4567) meet at [invoke_v2_entry_in_vm](../../../../../../archon/src/cli.rs#L4380). It installs `set_execution_control(Default::default(), cancellation.clone())` before either arm. The optional benchmark driver can then clear it for eligible isolated registrations. The optional watchdog is a separate decision. `--timeout 0` cannot by itself produce an uncontrolled VM.

[ExecutionControl::charge_step](../../../../../../telos-core/src/vm/execution_control.rs#L67) checks cancellation and increments a saturating step count. The default budget has no step cap, allocation cap or deadline. [check_execution_control](../../../../../../telos-core/src/vm/api.rs#L610) only rescans the heap every 256 steps when an allocation limit is set. Do not charge that scan to the default benchmark.

[run_until_inner](../../../../../../telos-core/src/vm/dispatch.rs#L4564) services execution control and GC before each physical iteration. For chunks with a transform index it can also fetch a plan and call an out-of-line executor. [intrinsic_batching_allowed](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L990) rejects every such plan under active control or histogram/trace builds. [wrapper_elision_is_legal](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1242) independently denies forwarding-wrapper removal under control. Ordinary guarded intrinsic hits remain possible. Zero fusions in a histogram say nothing about the unrestricted path.

| Run | Purpose | What to check before interpreting it |
|---|---|---|
| Release, registered Archon bench | User-facing supervised throughput | Same watchdog setting and isolation. Control active. No timing instrumentation |
| Release, direct VM, no controller | Unrestricted guest throughput | Same admitted code, adapter, initialization and outputs. Control absent. Record reactor state |
| Release, direct VM, default controller | Isolate control within one driver | Same inputs as unrestricted. Never use the absolute difference as a savings estimate |
| `runtime-counters` only, repeat each policy | Physical attribution | Verify actual control entries, wrapper denials, executed transforms, preconditions and misses. Discard times |
| `opcode-histogram` separately | Canonical opcode and successor inventory | Verify labels first. Batching is disabled. Compare with physical counts only after reconciling mode and logical retirement |
| Step/deadline/allocation limits, GC stress, active reactor, tracing | Correctness and service latency | Match each policy with itself. Exercise cancellation, exact error IP, fairness, wakeups and root safety |

## First capture

1. Freeze the relevant working contents and lockfiles per arm. This worktree has changes beyond HEAD. Record the base revision, diff and untracked inputs. Capture the toolchain, CPU, OS, power state and build configuration. Hash the artifacts and executables. Use one matching Universe per arm. Confirm Ecom and control sources match between arms. A Git tree ID alone misses local edits.
2. Check the [repaired labels](priority-0/labels.csv) after each bytecode change. Preserve the numeric mapping. Derive names and indices from one exhaustive definition or verify every variant against an independently named witness. Test singleton, pair, reset and totals, including indices 78, 84, 88, 95, 96 and 105. Check all consumers of `Bytecode::name`. This repair needs no portable opcode renumbering.
3. Check the [implemented probes](priority-0/writers.csv) and extend the event inventory below for the proposed experiment. Use a known-positive and a deliberately excluded case for every critical path. An absent event has to be distinguishable from an absent probe. Keep counters VM-local, feature gated and reset after warmup. Aggregate outside the hot loop. Preserve raw per-site records separately from text summaries.
4. Confirm outputs, site inventories and measured iterations. Sample the **timed interval** of a separate release run for inclusive and exclusive CPU, host allocations and call stacks. Use a symbol map that matches that binary, or label a separate symbols build diagnostic. Keep profiler, trace and counter runs out of throughput tables. Link samples to opcodes with mechanism controls if the loop is one large symbol.
5. Derive visits per guest item, fraction eligible, cost of the joint path and confidence. Select the first experiment from the [decision table](README.md). Recapture after any change that alters the event mix.

[execute_bench_direct_entry](../../../../../../telos-core/src/modules/package_executable.rs#L2136) executes three warmups, resets counters, then measures at least five invocations, extending until 5 ms or 5,000 invocations. The interval includes the nullary adapter, any per-invocation receiver construction, guest execution, GC and loop/timer overhead. Compilation, package admission, VM bootstrap, registration and warmups are outside it. Record those costs separately, especially when shifting work to installation. A single `BENCH` line represents one window. Treat it as one observation.

### Standard supervised commands after whole-package admission

Run from the worktree root on the pinned toolchain. The commands below are for a future session. Use separate target directories for the three builds and build serially. Set `OUT` to an isolated directory for **one** arm. The repository [toolchain](../../../../../../toolchain.toml) selects `artifacts/universe.telosc`. Check that it belongs to the arm first.

```sh
OUT="$(mktemp -d)"
export RUSTFLAGS='' RUSTC_WRAPPER=''
cargo build --release -p archon --bin archon --target-dir "$OUT/time"
cargo build --release -p archon --bin archon --features runtime-counters --target-dir "$OUT/count"
cargo build --release -p archon --bin archon --features opcode-histogram --target-dir "$OUT/mix"

A="$OUT/time/release/archon"
"$A" test --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline
"$A" test --toolchain . --manifest-path benchmarks/vm/rif-layout-control/Archon.toml --lib --offline
"$A" bench --toolchain . --manifest-path benchmarks/vm/rif-layout-control/Archon.toml --lib --offline --filter genericDispatchControl
for row in signedFiscalRoundingBatch pricingEnterpriseBatch pricingStressBatch
do
  "$A" bench --toolchain . --manifest-path examples/ecom/Archon.toml --lib --offline --filter "$row"
done
```

Repeat the filtered commands with the count and mix executables for diagnostics. Require exactly one matching successful registration per filter. Record the raw ID, normalized callable, iteration count, elapsed total and output for each sample. Do not suppress failures. The [historical comparison runner](../../../../../../benchmarks/vm/rif-m6-layout.py#L60) demonstrates record validation and pairing but assumes special worktree/toolchain locations. Adapt those assumptions explicitly if reusing it.

**Current comparison driver.** Build Archon with the nondefault `runtime-bench-driver` feature. For a fresh VM bench registration with no deadline, use `--timeout 0` and an explicit `ARCHON_BENCH_CONTROL=supervised` or `ARCHON_BENCH_CONTROL=unrestricted`. The [same Archon host](../../../../../../archon/src/cli.rs#L4403) handles both. A missing policy marker invalidates that comparison. Keep ordinary builds, tests, deadlines and non-VM isolation supervised. The [retained campaign](priority-0/measurement-record.md) used a shared scratch target for disk space and a copy of each executable.

## Required attribution

Key a site by admitted module and prototype identity, logical instruction, source span and selected callable when available. Preserve the physical dispatch IP separately from fused `span_ip`. Use local integer indices during collection. Resolve names after timing. Diagnostic tallies must never change eligibility or supply proof.

| Where | Record | Sanity check |
|---|---|---|
| `invoke_at` and all terminal exits | Attempt, gateway, checked Tuple, direct IC hit, miss, rest, DNU, failure. Record caller/callee, selected method kind, world changes and boundary kind | Count each invoke once by its first dispatch path. Keep downstream nested events separate |
| Getter registration and activation | Known generated target, ordinary getter, direct projection, virtual projection, represented read, eligible site and first denial reason | Per-site generated activations agree with frame entry and successful return counts after accounting for errors |
| `activate_function`, exact and pattern branches, bound and associated helpers | Acquisitions versus activations by representation and invocation kind, shape decode, lookup, route, captured authority and rebind | One acquisition plus many calls. Exercise both the recipe gateway and ordinary Function.call |
| Environment predicates and entry | Signature, declaration, identity, snapshot lookup, receiver evidence, validation, specialization, cache hit, conformance completion and fallback | Distinguish evidence-free, evidence-required and unavailable. Closed-recipe reuse is already present |
| `push_frame`, Return, transfers, native entry | Frame pushes by target, normal returns, unwind, nonlocal exit, native reentry and fiber switch | Per fiber, pushes minus exits equal depth change. Include suspended frames |
| Transform heads | Candidate count, policy denials by reason, inputs bypassed, branches consumed, slow lanes, misses and reconstructed operands | Count actual skipped opcodes. A quickened attempt can miss. Separate physical dispatches from logical work |
| Construction and collection | Compiler decision and reason, dynamic construction site, descriptor, storage, guest bytes, host allocations, survivors, trigger, root/mark/sweep and full pause | Join compiler and runtime by site. Reconcile completed collections with causes including explicit and forced GC |

## Workloads and oracles

- Keep [Ecom](../../../../../../examples/ecom/src/stress.telos) unchanged. Its bench bodies discard results. In a separate parity driver assert `priceBatch(10000).minorUnits = 9,405,000` and `priceBatch(100000).minorUnits = 94,050,000` from the ten-order sum of 9,405. The fiscal sum should be **8,749,125**. An integer reference sums `q + int(r > 20 or (r == 20 and q is odd))` for `(q,r) = divmod(7*i,40)` and `0 <= i < 10000`. These are derived oracles, not observed guest results. Add negative tie and sign checks outside timing.
- [Generic dispatch](../../../../../../benchmarks/vm/rif-layout-control/src/control.telos) has 16,384 leaf calls and one final flip. Verify the final true state and the exact count. Use this as a positive control for activation changes and a layout control only when the change cannot affect the path.
- Add isolated plain getter, user getter, direct slot, local-only, source call, native gateway, alternating receivers, open generic, live Family, frozen method and invalidated-world loops. Cross source and source-denied artifact execution. Exercise large integers, mixed numeric misses, Unicode/text, collections and tuple/rest workloads so pricing cannot hide regressions elsewhere.
- For any scheduling or accounting change include fiber churn, timers, worker completions, pollables and a fixed large live heap with zero mutation. Record throughput and p50/p95/p99 delay, worst case, starvation, missed/duplicate completions and outstanding roots. Use whole-process RSS as a separate metric.

## Decision rule

For this plan, predeclare the affected primary row, a negative control and a minimum useful gain for the cost of the change. Run identical-binary A/A first. Use a same-binary semantic-preserving on/off control where possible, then a separately built production comparison. Alternate AB and BA in balanced order across at least ten independent paired windows per decision row. Keep thermal/load observations, individual ratios, median, range, direction counts and a paired interval. Repeat on a second quiet session or layout for a close decision. Code, stack and heap placement can distort otherwise plausible performance comparisons. [Curtsinger and Berger, Stabilizer](https://people.cs.umass.edu/~emery/pubs/stabilizer-asplos13-draft.pdf)

For a paired time ratio `candidate / control`, a prudent acceptance rule is a 95% paired bootstrap interval wholly below 1, with the median improvement exceeding both the predeclared threshold and A/A variation. Resample independent paired windows, retain the seed and use more pairs when resolution is poor. Apply the same test for a regression in controls and disclose every material regression. Inspect cold load, bytes per site, peak memory and tail latency whenever affected. Any semantic divergence, altered supervision, unresolved control regression or failure to move the intended structural count blocks adoption. A noisy row remains undecided.

For each candidate, estimate the upper bound using exclusive CPU share `f` on eligible work. If the local speedup is `k`, total speedup is at most `1 / (1 - f + f/k)` before new overhead. Even eliminating 5% of time buys at most 1.053×. At 30% share, doubling the path buys about 1.176×. Do not substitute opcode percentages for `f` or add inclusive caller/callee samples. Recalculate after each accepted change.
