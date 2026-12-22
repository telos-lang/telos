---
ticket_code: T0062
---

# opt.heap.guest-heap-mutation-byte-ledger — Account for retained guest bytes on mutation

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/heap/mod.rs::refresh_live_estimated_bytes scans objects; vm/api.rs::check_execution_control still refreshes every 256 steps.

**Remaining** Inventory capacity-changing mutations and compare deltas to full recomputation after growth, shrink, failure and GC. Remove periodic scans only after the ledger remains exact under shared storage.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0–P1 | Parent: [opt.heap.guest-allocation-and-collection](../open/opt.heap.guest-allocation-and-collection.md)

Dependencies: opt.runtime.observability-and-performance-qualification for counters; removes an accounting prerequisite for opt.runtime.interpreter-safepoints-and-execution-control.

## Problem and source evidence

Retained-byte estimates can lag capacity-changing mutation, so allocation-limited execution periodically scans the heap.

`telos-core/src/heap/mod.rs` updates `live_estimated_bytes` on insertion, collection and refresh. `telos-core/src/vm/api.rs` uses periodic full refresh during limited execution.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Define retained-size formulas and apply mutation deltas transactionally at owning mutation APIs. Retain full recomputation as a test/reference path before removing periodic refresh from normal budgeting.

## Invariants

Keep object and retained-byte pressure distinct, avoid double charging shared payloads, and never report logical bytes as RSS.

## Acceptance criteria

Compare ledger to full recomputation across growth/shrink, failed mutation, sharing and GC; check allocation-limit outcomes and verify zero periodic whole-heap refreshes in the normal path.

## Non-goals

No new collector or weakened execution limits.
