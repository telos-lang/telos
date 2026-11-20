---
id: TEST004.C3.P1
program: TEST004
checkpoint: TEST004.C3
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# TEST004.C3.P1 — Common test events

## Objective

Give `testkit` run/instance identity and typed test events, enforce their
per-instance lifecycle, and render existing `Harness` results through the
legacy sentinel adapter.

## Authority and fixed decisions

- Follow `docs/spec/next/testing/events.md`, `execution.md`, and
  `developer-api.md` together with the P0 outcome contracts.
- Event identity contains `TestRunIdentity` and `TestInstanceIdentity`;
  instances distinguish repeated executions of one `TestId`.
- The event family includes run start/finish, test start, all six terminal
  states, attributed output, attachments, and progress.
- Enforce one start and exactly one terminal event per instance; only output,
  attachments, and progress may occur between them. Interleaving distinct
  instances remains valid.
- `LegacyRenderer` consumes typed terminal events. Keep the current sentinel
  bytes compatible for existing Archon artifacts.
- `TestId` remains the P0 transitional identity until the compiler registration
  checkpoint replaces its construction; do not add reflection or invocation
  authority here.

## Work packages

### T1 — Identity and event algebra

Add run and instance identity values to `packages/testkit`, including explicit
identity equality. Add the closed `TestEvent` family and payloads needed by the
event specification. Preserve the existing six `TestOutcome` variants and
their failure details.

### T2 — Lifecycle validation

Add the smallest stateful event-stream owner that accepts events in order and
rejects duplicate starts, events outside an active instance, duplicate
terminals, run mismatches, and finishing a run with active instances. Support
interleaving separate test instances. Do not add serialization or transport.

### T3 — Legacy adapter integration

Map terminal `TestEvent` values to the existing `##archon-test` rendering.
Route `Harness` case reporting through typed event construction and the
adapter while preserving its current output and API behavior.

### G1 — Focused verification

- Add testkit cases for each terminal variant and event identity.
- Verify valid interleaving and reject every invalid lifecycle transition.
- Verify old pass/fail/skip sentinel output remains byte-for-byte compatible.
- Run only the `testkit` Archon runtime target and directly relevant Archon
  harness parsing regression if the integration changes its output.

Update `CHECKPOINT.md`, then write the P1 walkthrough and handoff with the
actual evidence and the still-open context/transport work.
