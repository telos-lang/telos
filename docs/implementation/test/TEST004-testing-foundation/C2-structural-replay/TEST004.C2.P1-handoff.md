---
id: TEST004.C2.P1
program: TEST004
checkpoint: TEST004.C2
kind: handoff
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C2.P1 — Handoff

`Evaluator.evaluate` owns a nested synchronous assumption scope in
`packages/hypothesis/src/property/evaluator.telos`. `Assume.enterEvaluation`
and `Assume.leaveEvaluation` save, clear, and restore the process-wide latch.
The scope supports nested property searches within one execution. Concurrent
or interleaved evaluations remain outside the contract.

The focused regression is in
`packages/hypothesis/tests/runtime/src/property/assume-ownership-test.telos`.
It covers swallowed rejection during generation and the predicate, nested pass
and discard isolation, and preservation of provider faults. The live Hypothesis
Archon target passed 87 cases using a fresh target directory. The invalid
package-local `packages/weave/Archon.lock` was removed; the root workspace lock
already includes `weave`. The previous testkit artifact digest mismatch came
from the existing target cache and did not recur with the fresh target.

Remaining C2 work is structural shrink coverage: collection reordering,
redrawing payloads when a variant changes, grouped byte/integer shrinking, and
runtime signals for `SizeGrowth`, `NoBaseBranch`, and `PersistedIncompatible`.
See the [checkpoint](CHECKPOINT.md) for the durable state. Common test identity,
events, static registration, catalog authority, and Archon execution planning
continue under their respective TEST004 checkpoints.
