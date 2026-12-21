---
ticket_code: T0065
---

# opt.runtime.route-plan-publication-prevalidation — Prevalidate immutable route plans at publication

Priority: P1 | State: CLOSED / MEASURED_VERIFIED — [achieved log](../../logs/opt/2026-12-06-runtime-prevalidated-route-plans.md), [rank 11 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-11-opt.runtime.route-plan-publication-prevalidation.md) | Parent: [opt.runtime.dispatch-route-and-family-execution](../open/opt.runtime.dispatch-route-and-family-execution.md)

Dependencies: opt.runtime.observability-and-performance-qualification for per-call work counters; coordinate opt.runtime.dispatch-world-batched-publication.

## Problem and source evidence

Typed route calls repeatedly prepare and validate structural inputs that do not depend on argument values.

`telos-core/src/vm/dispatch.rs`: `VM::select_route_arms` builds and sorts slots and checks index, rank and diagnostic products on the call path.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Construct an immutable captured plan before publication; prevalidate slot indexes, ordering/ranks and diagnostics once. Keep value/argument-dependent predicate admission and arm selection at invocation.

## Invariants

Reject invalid routes before publishing, preserve diagnostic ordering and world capture semantics, and keep redefinition isolated to the successor generation.

## Acceptance criteria

Compare selected arms and diagnostics across existing typed dispatch cases, reject malformed plans, exercise old captures, and count structural allocations/sorts at warm calls.

## Non-goals

No precomputation of value-dependent decisions or changes to dispatch specificity.
