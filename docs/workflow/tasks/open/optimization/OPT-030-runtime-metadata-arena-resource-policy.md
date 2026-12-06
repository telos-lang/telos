# OPT-030: Bound runtime metadata arena growth

Priority: P0–P1 | State: OPEN | Parent: [OPT-003](OPT-003-runtime-metadata-memory-and-resource-lifetime.md)

Dependencies: OPT-010 for counters; coordinate OPT-002 and OPT-021.

## Problem and source evidence

Runtime metadata arenas intern append-only entries without one consistent per-VM resource policy.

`telos-core/src/typing/environment.rs`, `conformance_environment.rs`, `overlay.rs` and `registry.rs` hold environment, evidence and overlay interning and allocation paths.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Expose current/peak entry and retained-byte counters; reserve before publication, enforce configurable per-VM caps and return typed exhaustion. Discard incomplete transactions and do not charge interner hits twice.

## Invariants

Preserve stable IDs, referential validity and current ownership; no counter or arena changes on failed reservation.

## Acceptance criteria

Exercise limits separately and in combination, repeat identical inserts, fail midway through overlay publication and verify counters and existing handles remain valid.

## Non-goals

No moving metadata GC, ID recycling or claim that logical arena bytes equal RSS.
