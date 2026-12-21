# <Subsystem> — <specific achieved improvement>

Date: YYYY-MM-DD
Subplan/task: <link and local task ID>
Status: STRUCTURAL_VERIFIED | MEASURED_VERIFIED
Source: branch, HEAD, working-tree/build fingerprint, artifact/schema/Universe fingerprint

## Problem and baseline
Describe the actual observed cost, call path and workload; link raw baseline evidence.

## Implemented change
List code locations, ownership changes, semantic invariants and why the work is eliminated rather than moved or hidden. Record decisions, limitations and known trade-offs.

## Verification
Exact commands, build mode/features, hardware, input sizes, iterations, exit status, test counts and evidence paths. State whether cold/warm/source-denied execution was verified. Include relevant failures; do not equate zero registered tests with success.

| Metric (unit) | Before | After | Delta | Evidence |
|---|---:|---:|---:|---|
| <counter or time or bytes> | | | | |

Use N/A with explanation for unavailable comparisons. For structural results provide before/after operation counts or a deterministic regression proving the work is absent. For timings report repeated trials and distribution; distinguish RSS, live heap, retained metadata and allocation churn.

## Remaining risks and follow-up
State unverified paths, invalidation/lifetime consequences, any concurrent changes, and the next task. Link to correctness and resource regression tests.
