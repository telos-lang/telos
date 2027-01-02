# Measuring execution cost

[Design index](../README.md) · 43 · Proposed contract

## Method

Separate source resolution, semantic analysis, compilation, artifact loading and VM bootstrap from guest execution. Prepare an executable once per configuration. Record preparation separately. For a warm measurement start just before issuing the first measured operation and stop at the last verified completion. If shutdown is outside that interval, time and report it independently. A process launch that rebuilds Universe cannot establish switch latency.

Record full revision, dirty diff identity, host and power state, toolchain, profile, allocator, enabled features, Universe digest, GC policy, tracing, workload seed and input size. Disable tracing for primary timing. Use matching instrumented runs to attribute allocation and switches. Establish the observer overhead before combining measurements.

Use an initial warm-up, then at least ten matched pairs alternating baseline and candidate order. Publish raw samples, median, spread and paired ratios. Extend a noisy run before accepting a small improvement. Treat a crash, a missing checksum, a zero-work run or a changed workload as invalid evidence. Distinguish observed results from design targets.

## Workloads

| Test | Controlled variable | Denominator and check |
|---|---|---|
| Direct ping-pong | Two prestarted fibers with stable stack capacity | Count actual transfers. One full round normally includes two. Verify a token sequence. |
| Stack depth | Same ping-pong at 1, 10, 100, 1,000 nested live calls | Time and allocations per transfer. Exclude entry construction. Assert every return. |
| Create and release | Up to one million independent executions | Separate creation, start, terminal drain and disposal. Verify the expected number of entries. |
| Churn | Repeated creation, call and drop | Total allocations and time per terminal result. Check checksum. |
| Held population | 100,000 parked executions, then up to one million if memory permits | Retained bytes per live wait, ready and waiting counts, GC cost, peak and recovery after release |
| Ready await | Repeated reads of an already settled future | No registration or fiber creation. Verify accumulated values. |
| Pending await | One explicit delayed resolution per wait | Registrations, wakeups, allocations and time per completed result |
| Transformation chain | Up to 100,000 callbacks | Scheduled items and fiber creations per stage. Verify final value and failure position. |

For the large population increase in documented steps. Set a host memory stop before running. If stopped report the largest completed level and reason. Do not extrapolate a passing million-wait result. Compute retained slope from comparable post-collection populations. Include the empty-driver baseline and independent payload control.

## Existing sources

[Spawn and yield](../../../../../benchmarks/vm/fiber_spawn.telos) mixes creation and switching. [Churn](../../../../../benchmarks/vm/fiber_churn.telos) repeatedly reaches terminal state. [Chained fibers](../../../../../benchmarks/wren-suite/fibers.telos) and [Skynet](../../../../../benchmarks/concurrency/skynet.telos) stress different call patterns. [vm_bench](../../../../../telos-core/benches/vm_bench.rs) shows the existing harness. Inspect the current setup interval and assertions before reusing any number. Historical comments do not establish current throughput.

A direct switch win that loses on realistic [loaded workloads](44-load.md) needs explanation and a new acceptance decision. Keep the simpler representation when cost differences fall inside run-to-run variation.
