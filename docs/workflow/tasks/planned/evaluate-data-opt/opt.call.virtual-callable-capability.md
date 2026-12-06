# opt.call.virtual-callable-capability — Virtualize non-escaping callable capabilities without freezing live semantics

State: **PLANNED / NOT AUTHORIZED**  
Rank: **7 of 17**  
Priority: **P0–P1**  
Estimated effort: **L**  
Expected benefit: **Very high in pricing**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Represent non-escaping capabilities as compiler-known receiver/selector/authority/evidence tuples until an actual representation boundary requires the runtime object.

## Problem

Local acquisition such as `let apply = &policy.apply(_)` can force capability/receiver materialization and repeated invocation machinery despite purely local callable use.

## Dependencies

`opt.proof.optimization-facts`; `opt.call.selected-activation`; benefits from exact inlining.

## Planned implementation slices

1. Trace the exact Ecom callable representation first.
2. Define virtual capability state that distinguishes live Family from frozen BoundMethod.
3. Keep local invoke-only capabilities virtual and route through selected activation/inlining.
4. Materialize on return, opaque call, dynamic storage, collection, escaping capture, or reflection.
5. Add differential tests proving live Family is never silently frozen.

## Acceptance evidence

- Eligible local capabilities allocate no runtime capability object.
- Receiver products may remain virtual when no other boundary requires materialization.
- Live/frozen semantics match canonical behavior.
- Pricing telemetry demonstrates whether this removes the `&policy.apply(_)` boundary.

## Start gate

Representation tracing is mandatory before changing acquisition.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
