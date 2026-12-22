---
ticket_code: T0055
---

# opt.runtime.dispatch-world-batched-publication — Batch dispatch-world publication

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/vm/dispatch_world.rs::with_recaptured_class clones the map and publish_dispatch_class publishes one class.

**Remaining** Identify the installation boundary where intermediate worlds are unobservable. Count map copies and compare serial rows, old captures, reentrant mutation and rollback.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P1 | Parent: [opt.artifact.installation-and-runtime-projection](../open/opt.artifact.installation-and-runtime-projection.md)

Dependencies: opt.runtime.observability-and-performance-qualification for install/copy counters.

## Problem and source evidence

Coherent package installation can recapture multiple classes before guest code may observe the new dispatch world.

`telos-core/src/vm/dispatch_world.rs`: `DispatchWorld::with_recaptured_class` clones the class-row map on each call; class recapture publishes a successive generation.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Collect changed classes within an existing coherent publication transaction, capture each row once, clone the map once and publish a single immutable successor. Retain single-class publication for independently observable mutations.

## Invariants

Preserve old capture ownership, cache invalidation and visibility ordering. Failed or abandoned installation must not leak a partially published world.

## Acceptance criteria

Count map copies for N changed classes, compare final rows with serial recapture, and test old captures, reentrant observers, rollback and duplicate class recapture.

## Non-goals

No dispatch precedence change or batching across guest-observable mutation boundaries.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
