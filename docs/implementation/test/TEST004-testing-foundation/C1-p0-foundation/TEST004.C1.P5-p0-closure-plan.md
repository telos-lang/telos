---
id: TEST004.C1.P5
program: TEST004
checkpoint: TEST004.C1
kind: plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C1.P5 — P0 correctness and certification

Work from `next` at or after `1c9d39566fe8efc730f01ccca4773a09de3393e9`.
Use the [NEXT testing specification](../../../../spec/next/testing/README.md)
and the attached implementation requirements for the P0 gate.

1. Check whether the existing generic conformance fixes build and run the
   Hypothesis runtime target. Preserve the typed strategy/provider path.
2. Return explicit failures without shrinking. Use the integer choice
   primitive for weighted branching, compare raised failure classes, and
   enforce recursive depth and the shared draw budget.
3. Route standalone and workspace invocations through one lane procedure.
   Remove the unused trailing argument surface.
4. Register every active Hypothesis fixture in Archon's runtime target.
   Restrict the Python utility to blocked compiler and runtime probes.
5. Check and build the Hypothesis runtime target. Run the testkit and
   Hypothesis runtime suites, the Archon source-fixture suites, and the
   standalone/workspace lane matrix.
