# opt.proof.optimization-facts — Project semantic authority into optimizer-consumable facts

State: **PLANNED / NOT AUTHORIZED**  
Rank: **4 of 17**  
Priority: **P0**  
Estimated effort: **M**  
Expected benefit: **Strategic enabler**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Define a narrow optimization-fact projection carrying stable semantic facts/authority recipes while excluding VM-local runtime IDs and caches from portable artifacts.

## Problem

Data, call, and numeric optimizers need exact semantic authority. Re-deriving it independently would create inconsistent mini type/proof systems.

## Dependencies

Existing semantic resolution, product-layout authority, executable-call preparation, and artifact identity rules.

## Planned implementation slices

1. Inventory authoritative exact Data/layout and callable-selection facts already produced.
2. Define product facts: exact constructor/type recipe, transparency, immutability, shape, physical layout, represented slots.
3. Define call facts: stable callable identity, authority, environment/evidence recipe, checked/interception/route semantics.
4. Specify artifact-safe versus VM-local fields and invalidation boundaries.
5. Migrate selected activation and product planning as first consumers.

## Acceptance evidence

- Optimizers consume projected authority rather than repeating semantic lookup logic.
- Artifacts contain no `ObjRef`, runtime descriptor ID, world generation, raw pointer, or VM-local cache.
- Insufficient authority conservatively falls back.
- The projection remains a view of canonical semantics, not a second semantic model.

## Start gate

Start after attribution defines the first concrete consumers.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
