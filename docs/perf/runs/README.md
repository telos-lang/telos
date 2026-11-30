# Published run bundles

These directories contain measurements and supporting evidence rather than
optimization proposals. A run ID is immutable after publication: append
corrections separately and link the corrected result.

| Run | Scope / status |
|---|---|
| [2026-10-19-perf003-p7](2026-10-19-perf003-p7/REPORT.md) | Independent P7 certification, cold/warm data, artifact digests, focused test logs; failed runtime attempts retained |
| [2026-10-27-rapid-feedback](2026-10-27-rapid-feedback/rapid-test-feedback-performance-2026-10-27.md) | Focused full-VM test feedback; historical local source/artifact comparison |

July VM A/B observations live together in the original
[optimization campaign](../history/vm-optimization/README.md).
The established machine-readable benchmark history and baseline index remain
in [benchmarks/results](../../../benchmarks/results/README.md).

## New run layout

    YYYY-MM-DD-<probe-id>-<short-sha>-<session>/
      REPORT.md          interpretation, decision, limitations
      PROBE.md           exact experiment design or reference
      metadata.json      revision, environment, command, build and identities
      raw/               unaggregated samples CSV/JSON, including failures
      logs/              output, correctness gates, traces
      SHA256SUMS         digest inventory (if generated)

Use only the files appropriate to the run; legacy bundles retain original
names and shapes. Generated scratch output remains under target/perf until
reviewed. See [methodology](../METHODOLOGY.md) and [result template](../templates/result.md).
