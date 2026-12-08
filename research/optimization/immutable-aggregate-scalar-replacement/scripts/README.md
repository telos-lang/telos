# IASR research scripts

Scripts in this workspace are research helpers, not production compiler tooling.

## Required future helpers

When T0019 attribution exists, prefer small deterministic scripts for:

- enabled/disabled bytecode opcode counts by fixture;
- attribution-record aggregation by planner/materialization reason;
- runtime product-counter deltas;
- per-site execution ranking;
- timing distribution summaries;
- provenance manifest generation.

## Rules

- never mutate shared Universe authority;
- never delete existing build/benchmark evidence;
- write generated results under the owning experiment/results or 03-measurements directories;
- record command, revision, binary hash and feature set;
- keep timing and counter-enabled runs separate;
- do not infer host allocation counts from guest heap counters;
- do not make network access part of a reproducible local experiment.

No helper script is required yet because the instrumentation schema is still research-only and production implementation is not authorized.
