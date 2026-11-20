---
id: TEST004.C1.P5
program: TEST004
checkpoint: TEST004.C1
kind: walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C1.P5 — Walkthrough

The `next` base `1c9d39566fe8efc730f01ccca4773a09de3393e9` already
contained the conformance layout changes needed by the P0 runtime target.
An isolated artifact build and runtime run on the starting tree passed.
The changes here retain `Strategy<T>.draw<P>` and its provider constraint.

Explicit failures now preserve the original tape and phase with zero
shrink work. Weighted branches use cumulative integer choices.
The system provider uses Universe's bounded generator so large weighted
domains remain reachable. Raised failures use runtime class identity in
Hypothesis and map to `FailureOrigin::Raised` in testkit. Recursive
expansion uses a branch-local depth limit and a shared size budget.

Archon shares runtime selection, source execution, and outcome aggregation
between standalone packages and workspaces. The 15-case invocation
matrix checks all three lanes across standalone, member, and workspace
invocations with both mixed and single-lane members. The unused test
argument forwarding declaration was removed.

All 16 active Hypothesis fixture modules register suites in the runtime
entry. The ten previous top-level fixtures retained their assertions and
now report cases through the harness. The Python script inventories or
runs deliberate blocker probes only.

See the [checkpoint](CHECKPOINT.md) for commands and measured results.
