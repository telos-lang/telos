---
id: TEST004.C3
category: TEST
program: TEST004
checkpoint: TEST004.C3
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# TEST004.C3 — Common runtime event substrate

## Objective and boundary

Add common run/test-instance identities, a typed event stream, and explicit
seed-bearing test context to `testkit`, with lifecycle validation and a legacy
sentinel adapter. This checkpoint owns the semantic model and transitional
`Suite`/`Harness` projection. Archon transport, compiler-issued `TestId`, static
registration, artifact catalogs, selection, and runtime entry authority remain
later checkpoints.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [TEST004.C3.P1](TEST004.C3.P1-common-test-events.md) | Run/instance identity, typed events, per-instance lifecycle, and legacy rendering | IN_PROGRESS | PARTIAL | UNVERIFIED | Review fixes in progress |
| [TEST004.C3.P2](TEST004.C3.P2-test-context.md) | Pass host run identity and seed context through context-aware suite cases | IN_PROGRESS | NOT_STARTED | UNVERIFIED | Active |

## Established invariants

- Existing `TestId`, `TestOutcome`, and `FailureOrigin` remain the P0 semantic
  inputs; this checkpoint does not freeze their transitional source-derived
  representation as compiler identity.
- A test instance has one start, may have output/attachments/progress while
  active, and has exactly one terminal event.
- Event streams may interleave instances while preserving each instance's
  lifecycle.
- Sentinel text is rendered from typed events; it is not the new event model.

## Active plan and next action

`TEST004.C3.P1` is active. Implement and exercise the common typed event model
in `packages/testkit`, preserving existing harness compatibility. P2 supplies
the explicit test identity and seed input required by Hypothesis stream
derivation. Runtime cancellation, output/attachment sinks, cleanup, and Archon
transport remain later work.
