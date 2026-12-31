# Benchmarks

From [the staged package](../README.md), use the first command to check all available small workloads. The next two show equivalent full-size entry points.

```sh
"$ARCHON" run --bin reactive --locked --offline
"$ARCHON" run --bin reactive --locked --offline -- subscript_map
"$ARCHON" bench --bench subscript_map --locked --offline
```

Smoke runs use one warmup and two checked samples. Full runs use ten warmups and fifty timed samples. [Harness](../src/bin/harness.telos) times the workload, then checks its result before accepting the sample. It reports the median of the two middle durations in microseconds and the corresponding operations per second. Setup, compilation and assertions in the verification callback fall outside the interval. Each graph operation includes its synchronous propagation. Getter throughput counts individual reads.

| Target | Full workload and assertion |
|---|---|
| [diamond_1000](diamond_1000.telos) | A single write crosses 1,000 diamonds. All pairs agree and the sink runs once. |
| [wide_fanout](wide_fanout.telos) | One sink sums 10,000 derived values and checks the arithmetic series. |
| [early_cutoff](early_cutoff.telos) | In a 500-node chain the last 499 evaluators stay idle on same-parity writes. |
| [proxy_hot_read](proxy_hot_read.telos) | Each sample reads a getter 100,000 times. Untracked reads allocate no member signal. Tracked reads share one member signal. This count does not measure VM heap allocations. |
| [subscript_map](subscript_map.telos) | A write to one of 5,000 keys reruns exactly one of 1,000 observers. |
| [attr_vs_proxy](attr_vs_proxy.telos) | Compare a signal, a proxy and an attributed field with the same observer oracle. Each write reruns one observer. |

See the [measurement record](../../STATUS.md) for completed samples, time limits and compiler failures.
