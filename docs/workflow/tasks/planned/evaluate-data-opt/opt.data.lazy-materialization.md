# opt.data.lazy-materialization — Sink and cache transparent-product materialization at the first real boundary

State: **PLANNED / NOT AUTHORIZED**  
Rank: **9 of 17**  
Priority: **P1**  
Estimated effort: **M**  
Expected benefit: **High**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Keep leaves virtual, materialize at the first true representation boundary, cache the resulting `Value`, and reuse it when one semantic materialization suffices.

## Problem

A few opaque whole-value uses can force eager lifetime-wide materialization even when earlier/later uses could remain scalar.

## Dependencies

`opt.data.materialization-attribution`; benefits from alias propagation.

## Planned implementation slices

1. Add optional cached materialization state to the product plan.
2. Emit first-use materialization at a dominance-correct boundary.
3. Reuse cached values for later opaque uses while projections continue from leaves where valid.
4. Specify loop/liveness/rooting rules to avoid unsafe hoisting/lifetime expansion.
5. Add multi-use, branch, loop, and nested-product differential fixtures.

## Acceptance evidence

- Multiple opaque uses materialize at most once when one semantic materialization suffices.
- Projection uses can remain scalar around the materialization boundary.
- Loop and GC rooting behavior matches canonical semantics.
- No observable allocation identity is introduced.

## Start gate

Start only if attribution shows eager whole-value materialization is material.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
