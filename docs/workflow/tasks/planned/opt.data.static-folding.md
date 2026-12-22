---
ticket_code: T0029
---

# opt.data.static-folding — Fold statically established Data construction, const calls, and projections

State: **PLANNED / NOT AUTHORIZED**  
Rank: **21 of 26**  
Priority: **P1**  
Estimated effort: **M**  
Expected benefit: **Medium**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Reuse the canonical static evaluator to fold eligible construction, const calls, and projection; lazily materialize ordinary Data only when runtime representation is required.

## Problem

Compile-time-known immutable Data can still enter runtime construction/projection when existing static evaluation authority could establish the value.

## Dependencies

Existing static-value/const evaluator authority; post-rank-13 profile.

## Planned implementation slices

1. Audit implemented `StaticValueData::Data`/Variant and const-call support first.
2. Fold fully static Data construction into stable static recipes/values.
3. Fold component projection from statically known Data.
4. Exercise admitted const-domain constructors such as `Rate.basisPoints`.
5. Treat budget exhaustion/ineligibility as ordinary runtime fallback.

## Acceptance evidence

- No second constant evaluator is introduced.
- Artifacts store stable recipes/values, never VM-local IDs.
- Static/runtime materialization has identical semantic behavior.
- Structural evidence shows eliminated runtime work where folding applies.

## Start gate

Audit completeness first; ticket may shrink if coverage already exists.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/modules/semantic_lowering.rs::project_static_constants and static_data_argument_mapping project existing static values and component identity. This is distinct from folding arbitrary proven calls in the compiler.

Define eligibility and source-free fallback for construction, calls and projections before implementation; preserve static resource and identity semantics. No tests or builds were run for this review.
