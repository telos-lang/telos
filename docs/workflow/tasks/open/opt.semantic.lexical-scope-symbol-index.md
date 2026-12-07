---
ticket_code: T0061
---

# opt.semantic.lexical-scope-symbol-index — Index active lexical bindings by symbol

Priority: P1–P2 | State: OPEN | Parent: [opt.bytecode.lowering-and-executable-footprint](opt.bytecode.lowering-and-executable-footprint.md)

Dependencies: opt.runtime.observability-and-performance-qualification for lookup-work measurement.

## Problem and source evidence

Local and captured-variable lookup repeatedly searches active lexical slots in reverse order.

`telos-core/src/compiler/lib/scope.rs`: `resolve_local_in` and `resolve_upvalue_in` use reverse local search and traverse enclosing function scopes.

This ticket isolates a finding from the parent's CONFIRMED audit verdict. See the [live-tree verification matrix](../../../plans/optimization/audits/2026-12-03-architecture-verification/ticket-verification-matrix.md). No independent audit verdict or performance result is assigned here.

## Implementation direction

Maintain a per-function symbol-to-active-binding stack and update it on declaration and scope exit. Preserve the existing upvalue table and its ordering.

## Invariants

Preserve shadowing, declaration-before-use, initializer visibility, mutability, original capture identity and deterministic upvalue slot assignment.

## Acceptance criteria

Differentially compare emitted instructions and diagnostics for nested shadowing, pre-declaration reads, closures, recursive captures and mutable bindings. Measure lookup work on wide/deep scopes.

## Non-goals

No change to name-resolution policy or nonlexical symbol lookup.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../../plans/semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [opt.semantic.lexical-symbol-index](opt.semantic.lexical-symbol-index.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
