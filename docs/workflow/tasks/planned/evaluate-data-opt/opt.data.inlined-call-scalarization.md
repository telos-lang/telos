# opt.data.inlined-call-scalarization — Carry virtual product structure through inlined call regions

State: **PLANNED / NOT AUTHORIZED**  
Rank: **10 of 17**  
Priority: **P0–P1**  
Estimated effort: **L**  
Expected benefit: **Very high**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Make virtual receivers/arguments/results flow through inlined bodies so hot Data-heavy expressions collapse to scalar leaves until a true semantic boundary.

## Problem

Inlining exposes constructors, receivers, arguments, projections, and returns, but product planning must treat the resulting region as continuous scalarization rather than reintroduce artificial boundaries.

## Dependencies

`opt.call.exact-inline`; `opt.proof.optimization-facts`; existing LANG005 virtualization.

## Planned implementation slices

1. Substitute virtual receivers/arguments into inlined bodies.
2. Recognize fresh transparent results, argument forwarding, projections, and nested product results.
3. Materialize only genuinely opaque operations inside the inline region.
4. Add fixtures for `Money.plus`, `DiscountPolicy.apply`, `Rate.apply`, and nested combinations.
5. Perform the mandatory full re-profile after landing.

## Acceptance evidence

- Pricing loops can reach zero loop-time `Money` materialization/projection where no opaque boundary remains.
- Fiscal loops can keep `Rate` leaves virtual through inlined `Rate.apply`.
- The mechanism is generic over supported transparent product shapes.
- The post-rank-10 profile reorders the residual queue.

## Start gate

End of the first compiler wave; establishes a hard re-profile gate.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
