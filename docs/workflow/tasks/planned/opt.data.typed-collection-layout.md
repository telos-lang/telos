---
ticket_code: T0033
---

# opt.data.typed-collection-layout — Specialize homogeneous collection layout for exact transparent Data

State: **PLANNED / NOT AUTHORIZED**  
Rank: **26 of 26**  
Priority: **P3**  
Estimated effort: **XL**  
Expected benefit: **Very high in data-heavy collections**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Allow exact homogeneous collections to adopt specialized element layouts with canonical boxing/materialization bridges at dynamic boundaries.

## Problem

Exact transparent collection elements may still occupy universal boxed `Value` slots instead of packed product leaves.

## Dependencies

Mature product-layout facts; exact generic specialization; GC/layout contract design.

## Planned implementation slices

1. Define eligibility and specialization identity.
2. Design packed element layout and precise GC maps for reference-containing leaves.
3. Specify mutation, growth, iteration, reflection, and dynamic bridges.
4. Prototype one fixed-layout specialization before generalizing.
5. Measure memory density and iteration throughput against canonical `Value` storage.

## Acceptance evidence

- Specialized collections are semantically indistinguishable from canonical collections.
- No observable Data allocation identity appears.
- Dynamic/reflection boundaries materialize correctly.
- Implementation proceeds only as a separately justified future project.

## Start gate

Long-term P3; outside the first execution wave.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
