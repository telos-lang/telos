---
ticket_code: T0060
---

# opt.bytecode.compact-bytecode-cache-site-storage — Store caches only for eligible bytecode sites

Priority: P1–P2 | State: CLOSED / STRUCTURAL_VERIFIED — [achieved log](../../logs/opt/2026-12-06-runtime-prepared-invoke-sites.md), [rank 9](../../logs/planning/optimization/program/evidence/post-weave/rank-09-opt.call.predecoded-call-sites-slice-a.md), [rank 10](../../logs/planning/optimization/program/evidence/post-weave/rank-10-opt.call.predecoded-call-sites-slices-bcd.md) | Parent: [opt.bytecode.lowering-and-executable-footprint](../open/opt.bytecode.lowering-and-executable-footprint.md)

Dependencies: opt.runtime.observability-and-performance-qualification for opcode density and memory measurement.

## Problem and source evidence

Every emitted opcode gets both an inline and a global cache slot even though most opcodes use neither.

`telos-core/src/chunk.rs`: `Chunk::caches`, `gcaches` and the instruction append path create two entries per instruction. `telos-core/src/vm/dispatch.rs` consumes eligible invocation/global slots.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Measure opcode eligibility density, then evaluate compact site-indexed storage with direct lookup for invocation and global opcodes. Construct indexes consistently across source compilation and artifact materialization.

## Invariants

Keep instruction offsets, cache invalidation and capture semantics intact. Preserve direct hot lookup without requiring a generic map.

## Acceptance criteria

Compare slot counts and retained bytes against eligibility, run portable/source round-trips, and measure hit-path overhead and invalidation behavior.

## Non-goals

No new optimizer or bytecode ABI change without a separate demonstrated need.
