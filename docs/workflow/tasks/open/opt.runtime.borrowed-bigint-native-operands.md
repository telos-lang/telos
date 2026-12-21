---
ticket_code: T0066
---

# opt.runtime.borrowed-bigint-native-operands — Borrow heap-backed BigInt operands

Priority: P2 | State: OPEN / MEASURE FIRST | Parent: [opt.runtime.numeric-native-boundaries-and-value-operations](opt.runtime.numeric-native-boundaries-and-value-operations.md)

Dependencies: opt.runtime.observability-and-performance-qualification for limb-copy attribution; profile before implementation.

## Problem and source evidence

Numeric primitives copy heap integer limbs even for operations that only read the operand.

`telos-core/src/primitive/int.rs`: `expect_int_big` and `try_int_big`; `telos-core/src/primitive/number.rs`: `extract_int`. Small integers and heap operands become owned `BigInt` values.

This ticket isolates a finding from the parent's PARTIALLY CONFIRMED audit verdict. See the [live-tree verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Introduce lexical small/immediate and borrowed heap operand views. Start with comparison, hashing and sign/bit queries; use borrowed arithmetic only where the underlying operation supports it.

## Invariants

End borrows before guest allocation, GC or reentry. Preserve exact integer/float equality and hashing, signs, overflow promotion and existing small-int fast paths.

## Acceptance criteria

Differentially test mixed numeric keys and large signed operands, exact float boundaries and result allocation; count cloned limbs and compare workload profiles.

## Non-goals

No BigInt representation change or weakening of mixed numeric equality/hash.
