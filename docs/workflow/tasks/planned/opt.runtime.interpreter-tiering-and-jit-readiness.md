---
ticket_code: T0144
---

# opt.runtime.interpreter-tiering-and-jit-readiness — Define interpreter tiering and JIT prerequisites

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/vm/runtime_intrinsic.rs::intrinsic_batching_allowed provides guarded interpreter batching.

**Remaining** Profile post-Tier-1 dispatch and call activation, callable hotness and guard stability. Estimate amortization before any native-tier experiment.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P2 / deferred
Plan: [runtime-opt](../../plans/optimization/runtime/execution/README.md)

## Purpose

Set an evidence-based readiness gate for a future native execution tier. This ticket does not authorize a JIT implementation.

## Readiness criteria

Reconsider the work only when all of the following are supported by current evidence:

- interpreter dispatch or call activation remains a substantial share of a representative profile after the Tier-1 work;
- hot callables run enough iterations to amortize compilation and ongoing maintenance costs;
- Tier-1 executable metadata and guards have a stable representation;
- expected speedup exceeds the compile-time and maintenance overhead.

## First experiment

If the gate passes, begin with a two-function baseline Cranelift spike. Do not begin with full Ecom execution or an optimizing JIT.

## Required design boundary

Use the established guard, invalidation, and fallback vocabulary. A future native deoptimization design must account for logical bytecode position, operand stack, locals, runtime type and conformance environments, exception and control state, and fiber/frame identity.

Do not invent new invalidation semantics as part of this readiness review.

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
