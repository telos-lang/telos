# OPT-029: Account for retained guest bytes on mutation

Priority: P0–P1 | State: OPEN | Parent: [OPT-013](OPT-013-guest-heap-allocation-and-collection.md)

Dependencies: OPT-010 for counters; removes an accounting prerequisite for OPT-012.

## Problem and source evidence

Retained-byte estimates can lag capacity-changing mutation, so allocation-limited execution periodically scans the heap.

`telos-core/src/heap/mod.rs` updates `live_estimated_bytes` on insertion, collection and refresh. `telos-core/src/vm/api.rs` uses periodic full refresh during limited execution.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Define retained-size formulas and apply mutation deltas transactionally at owning mutation APIs. Retain full recomputation as a test/reference path before removing periodic refresh from normal budgeting.

## Invariants

Keep object and retained-byte pressure distinct, avoid double charging shared payloads, and never report logical bytes as RSS.

## Acceptance criteria

Compare ledger to full recomputation across growth/shrink, failed mutation, sharing and GC; check allocation-limit outcomes and verify zero periodic whole-heap refreshes in the normal path.

## Non-goals

No new collector or weakened execution limits.
