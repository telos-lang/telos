# IASR measurement status

M3 is specified but not yet measured.

The current source audit establishes useful existing runtime counters and compiler perf counters, but the instrumentation is not sufficient for trustworthy materialization attribution. T0019 remains the implementation owner for the missing planner/site/runtime correlation. In addition, current Data byte/allocation counters do not include secondary host allocations for Box<DataObject> and ProductWords::Heap.

A runtime E003 probe was intentionally aborted when the newly built runtime attempted to refresh shared Universe authority due producer-fingerprint mismatch. The canonical Universe artifact was not replaced. Do not collect IASR baselines until the binary/Universe provenance is compatible without implicit refresh.

See:
- instrumentation-requirements.md
- materialization-attribution.md
- baseline-protocol.md
- workload-selection.md
