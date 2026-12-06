# opt.call.selected-activation — Activate already-selected callable targets without redundant dispatch

State: **PLANNED / NOT AUTHORIZED**  
Rank: **5 of 17**  
Priority: **P0**  
Estimated effort: **M–L**  
Expected benefit: **High**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Create one selected-activation seam used after legal target selection; selection authority stays outside the seam.

## Problem

Some compiler/runtime paths know the legal callable target but still re-enter selector decoding, IC probing, hierarchy lookup, or general send machinery.

## Dependencies

`opt.proof.optimization-facts`; existing prepared invoke-site/target-pool work.

## Planned implementation slices

1. Specify authority classes: closed installed, current-world selected, trait selected, associated selected.
2. Unify executable target preparation and environment/evidence recipes.
3. Route one trait-selected callable through the seam first.
4. Preserve checked boundary, interception, access, evidence, traceback, and world semantics.
5. Add counters for selector decode, IC lookup, hierarchy lookup, and selected activation.

## Acceptance evidence

- Selected-call hits perform no redundant selector/hierarchy resolution.
- Current-world authority is guarded where required; frozen targets remain frozen.
- Canonical invoke remains fallback when authority is insufficient.
- The seam is reusable by exact inlining and future specialized ABIs.

## Start gate

Land one bounded selected-call lane before broad adoption.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
