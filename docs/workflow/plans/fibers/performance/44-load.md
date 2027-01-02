# Latency under sustained load

[Design index](../README.md) · 44 · Proposed contract

## Measure queue delay separately

Record monotonic timestamps or logical ticks for source readiness, observed ingress, committed wake, runnable selection and return to user code. Report each interval separately. Timer lateness is actual handler start minus the intended deadline. Wake latency is time from committed wake to first resumed instruction. Use equivalent clocks and count dropped samples.

Schedule arrivals independently of service completion for saturation tests. A producer that waits for each previous request can hide the worst backlog. Report offered rate, completed rate, rejected or cancelled count, peak queue length and the entire drain time. Record p50, p95, p99 and maximum with sample counts. Report censored requests when the run ends with unfinished work.

| Workload | What to vary | Evidence required |
|---|---|---|
| Fan-out | One result with many simultaneous observers and partial detach | One settlement, exactly the remaining deliveries, total and last-wake latency |
| Bounded channel | Producer count, capacity 0, 1 and N, slow consumer | Throughput, producer suspension time, FIFO sequence and high-water marks |
| Timer burst | Equal and staggered deadlines with unrelated ready work | No early delivery, stable ties, lateness and turns between event checks |
| Cancellation storm | Wide scopes, deep trees and cleanup waits | Request-to-observation and request-to-termination separately, roots after cleanup |
| Mixed CPU and I/O | Checkpoint spacing, scheduler turn bound and event batch limit | Longest wait for polling, longest runnable delay, evidence of progress in both directions |
| Parked generic calls | Depth, captures, associated witnesses and forced collection | GC time, retained bytes, exact post-resume types and occurrence identity |
| Driver comparison | Reference, optimized default and custom order | Per-turn cost with identical semantics where policies agree. Check the expected policy difference separately. |
| Repeated teardown | Shutdown during active timers and retained handles | Event, registration and heap counts after each cycle. Report growth trend. |

## Acceptance policy

Use a no-load control, a stable offered load, a saturated interval and a recovery interval for every latency claim. Correlate latency tails with GC and pending work. Plot the time series if percentiles conceal a growing backlog. Measure both a successful operation and a failed or cancelled one. In the no-checkpoint case use bounded host termination and describe starvation honestly.

Require exact correctness counts, zero unexplained active registrations after full teardown, zero duplicate wake admissions and compliance with the selected turn and event bounds. Select workload-specific latency and memory ceilings from a recorded baseline before tuning. No universal nanosecond target is justified yet. Reject an optimization that discards work, changes the observation order or silently trades an unreviewed tail regression for median speed.

A larger batch may improve throughput while delaying events. Smaller batches increase fixed cost per operation. Report the curve with the proposed default and at least two alternatives. Include the [measurement metadata](43-measurement.md) so a later run can distinguish an algorithm change from a different machine.
