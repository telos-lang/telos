---
id: TEST004.C2.P1
program: TEST004
checkpoint: TEST004.C2
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C2.P1 — Structural replay closure

## Objective

Complete the remaining structural replay acceptance: stable keyed generation
streams, framework-owned assumption discard, and executable nested strategies.

## Authority and fixed decisions

- The accepted testing requirements are in `docs/spec/next/testing/` and the
  supplied Testing Infrastructure Implementation Requirements Analysis.
- Preserve typed `Strategy<T>.draw<P>(DrawData<P>) where P |= ChoiceProvider`.
- Persist and shrink choices/regions, then replay strategies; never shrink
  generated values directly.
- Keep failure identity stable through shrinking and verification.
- Do not weaken generic conformance, type evidence, or replay-domain checks to
  make a probe pass.
- Inspect and extend the existing uncommitted P0/C2 changes in place; do not
  restore or replace them.

## Work packages

### T1 — Deterministic stream derivation

Use the explicit `TestContext` supplied by the common testkit checkpoint.
Derive each fresh stream from RNG version, context root seed, the context's
`TestInstanceIdentity.test`, generation phase, example ordinal, and lane
ordinal. Derivation must remain stable across order, workers, sharding, and
unrelated tests. Keep replay choice tapes independent of RNG. Add deterministic
tests showing different semantic keys diverge and the same key reproduces the
same stream.

### T2 — Framework-owned discard

Trace Telos exception/control-flow behavior from `Assume` through property
evaluation. Ensure user `catch` blocks cannot convert an assumption discard
into a pass or unrelated failure. Reuse an existing internal control channel
if one owns this invariant. If correct behavior requires a new VM/compiler
control-flow contract, stop before changing that architecture and report an
incident packet with the exact contract and alternatives.

### T3 — Nested strategy runtime closure

Resolve the two probes recorded in `CHECKPOINT.md` at their owning layers:

- recursively compose checked conformance evidence for nested conditional
  strategy prerequisites;
- resolve the correct instantiated type parameter when materializing a
  nested native `List<T>` result.

Keep the two probes separately runnable so artifact compilation cannot mask a
VM failure. Add focused regression evidence for the exact failure modes.

### G1 — Focused acceptance

- Run the keyed-stream unit/runtime cases.
- Run the discard-catch regression.
- Run each nested probe independently through the normal Archon test route.
- Run the complete Hypothesis Archon test target after all three work packages
  pass.

Record blocked or deferred gates truthfully. Do not run workspace certification
as part of this plan.

## Completion records

At completion, update this checkpoint and create the normal P1 walkthrough and
handoff. The P1 handoff should identify any remaining Milestone B acceptance
and the next common-runtime work.
