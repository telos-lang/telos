---
ticket_code: T0028
---

# opt.data.prepared-projection — Prepare exact projection metadata for unavoidable materialized Data

State: **PLANNED / NOT AUTHORIZED**  
Rank: **12 of 17**  
Priority: **P1**  
Estimated effort: **M**  
Expected benefit: **Medium–high residual**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Prepare stable component identity plus VM-local descriptor/slot data for exact materialized projections, with guarded fallback to the canonical resolver.

## Problem

After one-pass access and product scalarization, unavoidable materialized exact Data may still pay descriptor/component mapping on repeated projections.

## Dependencies

Post-rank-10 re-profile; existing opt.data.component-field-access-specialization (slice A) one-pass resolver.

## Planned implementation slices

1. Measure residual projection cost after the compiler wave.
2. Separate artifact-stable projection identity from VM-local descriptor/slot caches.
3. Implement monomorphic exact access first; keep generic/template caching bounded.
4. Preserve represented-storage `Rep.read`; exact semantic component does not imply passive raw load.
5. Add hit/miss and represented/non-represented differential tests.

## Acceptance evidence

- Hot exact materialized hits avoid registry/component remapping.
- Represented slots honor their representation contract.
- Descriptor mismatch falls back safely.
- Close/defer if the post-rank-10 profile shows projection is no longer material.

## Start gate

Do not implement before the mandatory re-profile.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
