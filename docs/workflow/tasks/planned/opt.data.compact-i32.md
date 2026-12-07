---
ticket_code: T0030
---

# opt.data.compact-i32 — Use a compact immediate representation for residual eligible one-field Data

State: **PLANNED / NOT AUTHORIZED**  
Rank: **22 of 26**  
Priority: **P2**  
Estimated effort: **L**  
Expected benefit: **Medium residual**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Introduce a generic descriptor-based `CompactDataI32` physical representation selected canonically at runtime, with existing heap fallback.

## Problem

If substantial one-field immutable Data remains after scalarization/inlining, heap `DataObject + ProductStorage` is disproportionate for small integer payloads.

## Dependencies

`opt.data.materialization-attribution`; mandatory post-rank-10 re-profile; representation parity audit.

## Planned implementation slices

1. Reconfirm residual allocation volume and i32 fit rate.
2. Define descriptor eligibility and canonical construction selection.
3. Add compact construction/extraction without consuming Some specialization bits.
4. Update class/type/equality/hash/`===`/render/reflection/pattern/wrapper paths for representation independence.
5. Run forced compact-vs-heap differential tests and retain/revert on measured value.

## Acceptance evidence

- Eligible in-range values allocate no `DataObject`/`ProductStorage`.
- Out-of-range or represented values keep the existing heap path.
- No source type such as `Money` is special-cased.
- Abandon the ticket if residual coverage does not justify semantic-surface cost.

## Start gate

Strictly residual and evidence-gated.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
