---
id: TEST004.C2
program: TEST004
checkpoint: TEST004.C2
kind: checkpoint-record
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
---

# TEST004.C2 — Structural generation and replay

## Implemented and exercised

The active Hypothesis suite covers immutable preorder regions, nested span
containment, LIFO token authority, and rejection of mismatched recorded
topology. The deterministic shrink pipeline removes optional payloads
and list elements before trying primitive edits. It measures complexity
from the replayed example and verifies the same failure on the final tape.
Runtime coverage includes full optional and flat-list searches and nested
product span remapping. The default `Property.check` evaluates standard
edges before using the fresh provider factory.

Recorded `Example` values enforce topology during replay. Edits that remove
a span are pending tapes until a strategy draw reconstructs their topology.
Primitive edits retain the recorded topology, and the primitive pass
leaves controlling choices to structural passes.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [TEST004.C2.P1](TEST004.C2.P1-structural-replay-closure.md) | Deterministic stream identity, framework-owned discard, and nested-strategy compiler/runtime closure | IN_PROGRESS | PARTIAL | UNVERIFIED | Active |

## Compiler and runtime blockers

The reproductions are in `packages/hypothesis/tests/runtime/src/blocked/strategies/`.
They require separate runs so the artifact compilation failure cannot
mask the native runtime failure.

| Probe | Observed failure |
|---|---|
| `nested-strategy-evidence-test.telos` | A generic search instantiated with a strategy whose prerequisite is itself a conditional conformance needs a recursively composed runtime evidence environment. Artifact resolution rejects the nested derived environment. |
| `nested-list-materialization-test.telos` | A direct nested-list draw reaches the VM. Native result specialization fails before the first complete example is recorded. |

For the first probe, start at the derived conformance materialization in
`telos-core/src/modules/compile.rs` and the analogous projection in
`telos-core/src/modules/semantic_lowering.rs`. The semantic prerequisite is
available, but lowering treats another environment-bearing derived proof
as unsupported. The portable recipe represents nested slots, while
`materialize_single_conformance_slot_in_world` in
`telos-core/src/vm/dispatch.rs` restricts recursive materialization.
Determine how to project the checked nested type roots and evidence into
each selected callable's environment before changing that boundary.

For the second probe, follow the `List<T>()` type arguments from the
instantiated outer strategy's call environment to
`retain_native_result_runtime_type` in `telos-core/src/typing/reify.rs`.
Establish which type parameter the native result template cannot resolve.

To reproduce with Archon, copy the Hypothesis package source and manifest
into a scratch package beside a symlink to `packages/testkit`. Use one blocked
fixture as the scratch runtime target's `main.telos`, with the original
`support` module available. Run the normal `archon test` command on the
scratch manifest.

## Remaining acceptance

- Certify nested conditional strategies through the full property search.
- Derive fresh streams from version, run seed, test identity, phase, and ordinals.
- Make discard control framework-owned. A predicate can still catch `Discard`.
- Resume the common runtime and compiler registration at their respective
  specification gates.

## Active plan and next action

`TEST004.C2.P1` is active. Close the two reproduced nested-strategy failures,
derive generation streams from semantic run/test/phase context, and make
assumption rejection uncatchable by property code. Update the plan ledger and
verification evidence only after focused acceptance runs complete.
