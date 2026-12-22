---
ticket_code: T0031
---

# opt.call.unboxed-product-abi — Pass transparent product leaves across exact internal calls without boxing

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** compiler/lib/product_opt.rs::emit_virtual_materialization reconstructs whole products at the ordinary call boundary.

**Remaining** Measure residual non-inlined exact calls after scalar replacement. Verify leaf layout, GC rooting, generic and intercepted fallback and source-free bridge parity.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **17 of 26**  
Priority: **P2**  
Estimated effort: **XL**  
Expected benefit: **Potentially very high**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Add an internal specialized ABI for fixed transparent product leaves while retaining the canonical universal call ABI as the dynamic/opaque bridge.

## Problem

Non-inlined exact calls may still require universal materialized `Value` arguments/results even when caller/callee agree on a small transparent product shape.

## Dependencies

`opt.proof.optimization-facts`; `opt.call.statically-selected-direct-invoke`; `opt.data.inlined-call-scalarization` product-use/shape summaries; mandatory post-rank-13 profiling. Coordinate with `opt.proof.numeric-range` and `opt.runtime.typed-scalar-locals` so leaf ABI descriptors can later carry native scalar lanes without redesign.

## Planned implementation slices

1. Define eligible closed/exact internal calls and stable specialization identity.
2. Define leaf argument/result layout and precise GC maps.
3. Generate bridges to canonical `Value` materialization.
4. Keep checked/interception/generic/evidence semantics explicit.
5. Measure code-size/specialization count/call throughput against exact inlining.

## Acceptance evidence

- Eligible non-inlined exact calls pass leaves without Data boxing.
- Dynamic/intercepted/reflective/incompatible calls use canonical ABI.
- Artifacts do not serialize VM-local layouts/caches.
- The ABI is not made universal without separate evidence.

## Start gate

Deferred until post-rank-13 profiling proves residual exact non-inlined calls dominate after the compiler virtualization wave.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
