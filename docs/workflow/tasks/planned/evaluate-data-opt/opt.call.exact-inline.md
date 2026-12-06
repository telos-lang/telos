# opt.call.exact-inline — Inline small exact Telos callables under explicit authority

State: **PLANNED / NOT AUTHORIZED**  
Rank: **6 of 17**  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **Very high**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Add general exact-call inlining for small Telos bodies, with guards and canonical selected-call fallback when target/world authority is conditional.

## Problem

Tiny Data-heavy methods remain opaque call boundaries even when the compiler can prove the target, preventing existing product scalar replacement from seeing through them.

## Dependencies

`opt.proof.optimization-facts`; `opt.call.selected-activation`.

## Planned implementation slices

1. Define eligibility/profitability using body size, exactness, hot-loop position, product args/results, and unsupported control features.
2. Implement closed/stable exact-target inlining first.
3. Add guarded current-world inlining only after the stable lane is correct.
4. Preserve argument/result checks, interception, access, generic/conformance environments, route semantics, traceback, and safepoint obligations.
5. Expose inlined values to the ordinary product optimizer.

## Acceptance evidence

- Eligible tiny exact calls disappear from emitted execution.
- Guarded lanes fall back to selected activation.
- The mechanism works for non-Data exact methods too.
- Ecom structural evidence shows expected call boundaries disappear before timing attribution.

## Start gate

Requires the selected-activation fallback seam.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
