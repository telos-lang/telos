---
ticket_code: T0066
---

# opt.runtime.borrowed-bigint-native-operands — Borrow heap-backed BigInt operands

Priority: P2 | State: OPEN / PARTIAL / MEASURE FIRST | Parent: [opt.runtime.numeric-native-boundaries-and-value-operations](opt.runtime.numeric-native-boundaries-and-value-operations.md)

Dependencies: opt.runtime.observability-and-performance-qualification for limb-copy attribution; profile before implementation.

## Current implementation and remaining work

`primitive/number.rs::BorrowedInt` distinguishes small and borrowed large integers. `borrowed_int_compare` and `borrowed_int_arithmetic` serve exact comparison and add/subtract/multiply, including intrinsic callers. `primitive/int.rs::expect_int_big` and `try_int_big` still clone large operands for operations such as bitwise and shift primitives.

Measure remaining limb copies by operation before expanding the borrowed lane. Start with read-only bit/sign queries and bitwise operations where borrowed APIs preserve the current semantics. Audit mixed numeric hashing and equality separately. The [architecture verification matrix](../../plans/optimization/program/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md) predates the landed borrowed lanes.

## Invariants

End borrows before guest allocation, GC or reentry. Preserve exact integer/float equality and hashing, signs, overflow promotion and existing small-int fast paths.

## Acceptance criteria

Differentially test mixed numeric keys and large signed operands, exact float boundaries and result allocation; count cloned limbs and compare workload profiles.

## Non-goals

No BigInt representation change or weakening of mixed numeric equality/hash.
