---
id: TEST004.C3.P2
program: TEST004
checkpoint: TEST004.C3
kind: implementation-plan
status: IN_PROGRESS
completion: NOT_STARTED
verification: UNVERIFIED
---

# TEST004.C3.P2 — Explicit test context

## Objective

Pass host-owned run identity, semantic test identity, and the root generation
seed from the transitional `Harness` into context-aware suite bodies so
Hypothesis can derive streams independently of execution order and workers.

## Authority and fixed decisions

- Follow `docs/spec/next/testing/execution.md`, `developer-api.md`, and
  `hypothesis/generation.md`.
- Context is an explicit capability passed to a test body. Do not add mutable
  process-global or fiber-global `currentTest` state.
- Archon owns the invocation identity and run seed. `testkit` accepts them; it
  does not mint another canonical run identity.
- Preserve the existing zero-argument `Suite.case` and `Harness.run` behavior
  during migration. Add one context-aware case route rather than changing the
  existing callback contract.
- For this plan, `TestContext` carries run identity, test-instance identity,
  root seed, and stable lane ordinal. Deadline/cancellation, filesystem,
  output/attachment sinks, and cleanup capabilities await the runtime execution
  checkpoint that owns them.

## Work packages

### T1 — Context value and context-aware registration

Add `TestContext` under `packages/testkit` with the instance identity, root
seed, and stable lane ordinal. Extend `Suite` with
`caseWithContext(name, body: (TestContext) -> Unit)` while retaining
zero-argument `case` closures. The context must identify the same test and
instance emitted by `TestEventStream`.

### T2 — Host-owned run input

Extend `Harness.runWithIdentity` to accept the root seed and stable lane
ordinal, construct one `TestContext` for each `TestInstanceIdentity`, and pass
it to context-aware bodies. Preserve the existing one-argument overload and
`run` as compatibility adapters; neither may claim to supply host-owned
identity or a production seed.

### G1 — Focused verification

- Verify a context-aware case receives the run/test/instance/seed/lane values
  supplied by the host.
- Verify the `test` accessor agrees with `context.instance.test` and that
  `context.run` agrees with `context.instance.run`.
- Verify legacy zero-argument cases and sentinel output still work.
- Verify repeated instances in one run have distinct instance ordinals and
  share the intended root seed.
- Run only the `testkit` Archon runtime target.

Update the checkpoint and create the normal walkthrough and handoff. Hypothesis
stream derivation is a dependent plan and must consume this API without adding
another identity source.
