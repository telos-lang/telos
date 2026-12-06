# opt.data.alias-propagation — Propagate virtual transparent products through immutable aliases

State: **PLANNED / NOT AUTHORIZED**  
Rank: **8 of 17**  
Priority: **P1**  
Estimated effort: **M**  
Expected benefit: **High**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Track safe equivalence between immutable bindings that refer to the same virtual product/subproduct so aliases do not force eager materialization.

## Problem

Binding-centric virtualization can treat an immutable alias as a whole-value observation although it preserves the same transparent value.

## Dependencies

Existing LANG005 product planning; may consume optimization facts.

## Planned implementation slices

1. Model direct immutable aliases of virtual products.
2. Extend to statically known subproduct aliases and virtual results.
3. Handle branch-local dominance conservatively and reject ambiguous joins.
4. Keep mutable/reassigned/opaque-captured/escaping aliases canonical.
5. Add nested Data/Tuple/Record alias fixtures and plan diagnostics.

## Acceptance evidence

- Alias-only projections emit no Data construction/component lookup.
- No mutable or dominance-ambiguous alias is virtualized unsafely.
- Remaining alias boundaries are attributable.
- The implementation composes with lazy materialization.

## Start gate

Begin after attribution if aliasing is material; otherwise remain P1.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
