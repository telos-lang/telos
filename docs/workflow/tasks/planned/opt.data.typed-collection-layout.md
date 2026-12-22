---
ticket_code: T0033
---

# opt.data.typed-collection-layout — Specialize homogeneous collection layout for exact transparent Data

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/product/storage.rs implements per-product storage; it supplies no homogeneous collection layout.

**Remaining** Measure homogeneous collection workloads and representation costs. Verify mutation, mixed elements, GC tracing and source-free fallback for unsupported element types.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **26 of 26**  
Priority: **P3**  
Estimated effort: **XL**  
Expected benefit: **Very high in data-heavy collections**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Allow exact homogeneous collections to adopt specialized element layouts with canonical boxing/materialization bridges at dynamic boundaries.

## Problem

Exact transparent collection elements may still occupy universal boxed `Value` slots instead of packed product leaves.

## Dependencies

Mature product-layout facts; exact generic specialization; `opt.data.materialized-nested-flattening` logical/physical leaf mapping; precise GC/layout contract design; `opt.data.proven-native-slot-layout` where native scalar lanes are used. The first prototype does not require native i64 arrays: flattening product wrappers while retaining universal `Value` leaves is already useful.

## Planned implementation slices

1. Define exact homogeneous-element eligibility and specialization identity.
2. Reuse the flattened logical product layout from materialized nested products.
3. Design element stride plus precise GC offsets within each element.
4. Prototype one fixed-layout AoS specialization before generalizing; do not introduce SoA without profile evidence.
5. Specify mutation, growth, iteration, reflection, slicing, and dynamic bridges.
6. Materialize a canonical element `Value` only when an API boundary requires it.
7. Add native scalar lanes only where numeric/representation facts authorize them.
8. Measure retained bytes, guest objects per element, and iteration throughput against canonical `Value` storage.

## Acceptance evidence

- Specialized collections are semantically indistinguishable from canonical collections.
- No observable Data allocation identity appears.
- Dynamic/reflection boundaries materialize correctly.
- Implementation proceeds only as a separately justified future project.

## Start gate

Long-term P3. Begin only after the rank-13 virtualization wave and residual materialized-layout work establish that homogeneous product collections remain a dominant memory/locality cost.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
