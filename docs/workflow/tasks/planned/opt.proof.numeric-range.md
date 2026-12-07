---
ticket_code: T0032
---

# opt.proof.numeric-range — Carry physical integer/range proofs for safe guard elimination

State: **PLANNED / NOT AUTHORIZED**  
Rank: **14 of 26**  
Priority: **P2**  
Estimated effort: **L**  
Expected benefit: **Medium–high in numeric kernels**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Add a conservative numeric fact lattice that can prove immediate compatibility or bounded ranges without narrowing Telos integer semantics.

## Problem

Semantic `Int` does not imply immediate machine representation or bounded range, so intrinsic guards must remain without separate physical proof.

## Dependencies

`opt.proof.optimization-facts`; existing immediate-Int RIF lanes.

## Planned implementation slices

1. Define unknown/immediate-compatible/exact/range facts with conservative join/widening.
2. Propagate through a minimal arithmetic subset first.
3. Remove only guards whose full physical invariant is proven.
4. Expose compact-Data eligibility only when value and descriptor proofs both exist.
5. Add LargeInt/overflow adversarial fixtures.

## Acceptance evidence

- `Int` annotation alone never removes an immediate guard.
- Only proven physical/range facts eliminate checks.
- Overflow/BigInt promotion remains exact.
- No host-width integer semantics leak into Telos `Int`.

## Start gate

Defer until residual guard cost is measured.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
