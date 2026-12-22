---
ticket_code: T0084
---

# opt.semantic.coverage-gadt-row-budget-scaling — Bound coverage/GADT search and enforce row-solver resource gates

Priority: **P1**  
State: OPEN  
Depends on: opt.semantic.preserve-resource-outcomes-and-budget-provenance, opt.semantic.work-attribution-and-budget-diagnostics  
Coordinates: opt.compile.incremental-query-locality finite-enum work; opt.semantic.row-solver-transaction-journal/opt.semantic.row-normalization-and-lacks-index/opt.semantic.row-streaming-diff for row algorithms

## Scope correction

This ticket owns:

- pattern coverage/usefulness resource behavior;
- inhabitation search;
- GADT local proof resource behavior;
- budget-specific acceptance for row solving.

It does **not** own row solver transaction/normalization/shape-allocation algorithms; opt.semantic.row-solver-transaction-journal, opt.semantic.row-normalization-and-lacks-index and opt.semantic.row-streaming-diff do.

## Coverage current anchors

`checker/coverage/usefulness.rs` charges shared checker steps during usefulness search.

`checker/coverage/inhabitation.rs` charges search work while visiting domains/types.

The match checker performs per-arm resolution/usefulness and residual/exhaustiveness work.

Existing PlainEnumResidual work improved a known wide-enum case. That optimization must remain intact.

## Coverage requirements

Add attribution for:

- arm classification;
- residual update;
- inhabitation visit;
- general matrix/search fallback;
- domain decomposition.

Then optimize only measured repeated work.

Safe candidate directions:

- memo domain decomposition for the same canonical subject/authority;
- retain incremental residual representations for shapes with exact algebra;
- avoid rebuilding equivalent residual space after every arm;
- bound fallback search separately.

Do not weaken exhaustiveness/redundancy diagnostics.

## GADT requirements

`checker/gadt_proof.rs` already has shared step and type-depth checks.

Required:

- caller control always propagated;
- exact subproblem memo may be introduced only with local rigid/case identity in key;
- existential/rigid scope cannot be erased for reuse;
- BudgetExceeded/Cancelled never become impossible-pattern or owner-conflict proof.

## Row resource requirements

Algorithm ownership:

- transactional clone removal: opt.semantic.row-solver-transaction-journal;
- normalization/lacks indexing: opt.semantic.row-normalization-and-lacks-index;
- proportional row-difference temporary reduction: opt.semantic.row-streaming-diff.

SBUD gates:

- authoritative row calls use inherited control;
- no `Budget/Cancelled -> KindMismatch`;
- row work has attribution;
- local row caps do not reset root usage;
- rollback/checkpoint and streaming-diff work are bounded and observable;
- output field-equation ordering/resource terminals remain identical after allocation optimizations.

## Stress matrix

### Coverage

- 32/128/512 plain enum cases;
- payload enum patterns;
- nested tuple/record patterns;
- or-patterns;
- guards;
- recursive data;
- uninhabited cases;
- GADT-refined cases.

### GADT

- nested constructor proof depth;
- local rigid count;
- repeated equivalent subgoals;
- blocked/cyclic evidence.

### Rows

- field count;
- row variable count;
- alias chain depth;
- open tail chains;
- shared ancestor rows;
- occurs-check adversary;
- rollback-heavy failed unification;
- alternating left/right field differences.

## Terminal correctness tests

Under tiny budgets/cancellation:

- no arm becomes “impossible” solely because search stopped;
- no exhaustiveness success is inferred from incomplete search;
- no GADT conflict is fabricated;
- no row kind/lacks mismatch is fabricated.

## Acceptance

- Existing finite-enum scaling remains correct.
- Non-plain shapes have explicit bounded search behavior.
- Structural counters identify actual search growth.
- SCO row optimizations satisfy SBUD terminal/control rules.
- Cold/incremental match/GADT products remain equivalent.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.semantic.remaining-budget-coverage](opt.semantic.remaining-budget-coverage.md), [opt.semantic.row-streaming-diff](opt.semantic.row-streaming-diff.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/checker/coverage/usefulness.rs::PlainEnumResidual and charge_search_work already bound and specialize part of coverage; inhabitation.rs charges steps and SCC iterations. types/row_solver.rs retains transactional solving.

Qualify attribution and resource terminals across wide enums, GADT and row stress cases. Keep row algorithm ownership with its dedicated tickets. No tests or builds were run for this review.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
