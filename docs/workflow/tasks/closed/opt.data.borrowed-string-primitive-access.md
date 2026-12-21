---
ticket_code: T0058
---

# opt.data.borrowed-string-primitive-access — Borrow string and join operands

Priority: P1 | State: CLOSED / STRUCTURAL_VERIFIED — [achieved log](../../logs/opt/2026-12-06-runtime-borrowed-string-primitives.md), [rank 4 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-04-opt.data.borrowed-string-primitive-access.md); unrelated package baseline failures are documented there | Parent: [opt.data.collections-text-and-iterator-allocation](../open/opt.data.collections-text-and-iterator-allocation.md)

Dependencies: opt.runtime.observability-and-performance-qualification for allocation measurement.

## Problem and source evidence

Read-only string primitives copy input buffers, and join copies the list before processing it.

`telos-core/src/primitive/mod.rs`: `expect_string` returns `String`; `telos-core/src/heap/string.rs`: `StringObject::value` clones; `telos-core/src/primitive/string.rs`: concat and `rawJoin` use owned inputs, including a list `.to_vec()`.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Borrow `&str` and the list slice in a lexical, non-reentrant phase. Construct one output buffer and end all heap borrows before guest allocation or VM reentry.

## Invariants

Preserve errors, Unicode/byte behavior, ordering, aliasing and GC rooting. Avoid borrowing across a call that can allocate guest objects.

## Acceptance criteria

Compare empty/Unicode/large concat and join, invalid elements and alias/GC controls; count copied input bytes and allocations.

## Non-goals

No string representation redesign, rope or wider collection rewrite.
