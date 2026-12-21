---
ticket_code: T0144
---

# opt.runtime.interpreter-tiering-and-jit-readiness — Define interpreter tiering and JIT prerequisites

Priority: P2 / deferred
State: PLANNED / DEFERRED — no native-tier implementation until Tier-1 metadata and guards stabilize and interpreter overhead remains material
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
