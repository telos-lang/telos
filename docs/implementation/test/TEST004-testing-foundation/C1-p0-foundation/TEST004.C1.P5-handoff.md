---
id: TEST004.C1.P5
program: TEST004
checkpoint: TEST004.C1
kind: handoff
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C1.P5 — Handoff

Run Hypothesis through `archon test --manifest-path packages/hypothesis/Archon.toml`.
The runtime entry is the fixture inventory. The Python helper accepts only
`tests/runtime/src/blocked` paths.

Use `SearchEngine.run` for a fresh-only provider test or `runPhases` for
explicit and edge tapes. Ordinary `Property.check` draws standard edges
before invoking the fresh factory. The reported phase belongs to the
original example, including after shrink and verification.

For remaining structural work, start with
[TEST004.C2](../C2-structural-replay/CHECKPOINT.md). The P0 runtime suite and
the nested generic-strategy probes exercise different compiler paths.
