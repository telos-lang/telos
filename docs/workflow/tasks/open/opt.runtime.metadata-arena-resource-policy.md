---
ticket_code: T0063
---

# opt.runtime.metadata-arena-resource-policy — Bound runtime metadata arena growth

Priority: P0–P1 | State: OPEN | Parent: [opt.runtime.metadata-memory-and-resource-lifetime](opt.runtime.metadata-memory-and-resource-lifetime.md)

Dependencies: opt.runtime.observability-and-performance-qualification for counters; coordinate opt.call.preparation-and-conformance-reuse and opt.proof.runtime-authority-composition.

## Problem and source evidence

Runtime metadata arenas intern append-only entries without one consistent per-VM resource policy.

`telos-core/src/typing/environment.rs`, `conformance_environment.rs`, `overlay.rs` and `registry.rs` hold environment, evidence and overlay interning and allocation paths.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Expose current/peak entry and retained-byte counters; reserve before publication, enforce configurable per-VM caps and return typed exhaustion. Discard incomplete transactions and do not charge interner hits twice.

## Invariants

Preserve stable IDs, referential validity and current ownership; no counter or arena changes on failed reservation.

## Acceptance criteria

Exercise limits separately and in combination, repeat identical inserts, fail midway through overlay publication and verify counters and existing handles remain valid.

## Non-goals

No moving metadata GC, ID recycling or claim that logical arena bytes equal RSS.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/typing/conformance_environment.rs interns shared Arc payloads for environment and existential evidence; typing/environment.rs and overlay.rs retain ID-indexed entries. Existing hits avoid new entries.

A uniform reservation/byte-cap policy across these arenas and atomic overlay publication remains open. Account shared payloads once and preserve stable IDs on failure. No tests or builds were run for this review.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
