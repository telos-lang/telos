---
ticket_code: T0078
---

# opt.semantic.preserve-resource-outcomes-and-budget-provenance — Preserve resource outcomes and exact budget provenance end-to-end

Priority: **P0 correctness**  
State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)  
Depends on: none  
Coordinates: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.bounded-authoritative-relation-calls

## Objective

Establish one invariant across semantic suboperations, expressions, callable analysis and SemanticDb:

> `Cancelled`, `BudgetExceeded(report)` and internal operational failure remain operational terminal states until the query driver handles them. They never become semantic mismatch, generic `Blocked`, or a fabricated budget report.

## Verified defects

### A. Row solver collapses resource failure to semantic mismatch

`telos-semantic/src/types/row_solver.rs::RecordRowSolver<TypeId>::unify` creates fresh control and maps:

~~~rust
Err(ControlFailure::Cancelled | ControlFailure::Budget(_))
    => Err(RecordRowFailure::KindMismatch)
~~~

This can turn inability to finish into a false semantic rejection.

### B. Callable status drops the report

`checker/analysis.rs::CallableAnalysisStatus` contains only the marker:

~~~rust
BudgetExceeded
~~~

while expression `AnalysisStatus` carries `BudgetExceeded(BudgetReport)`.

### C. Body finalization does not have a complete terminal mapping

`CheckingContext::record_terminal_status` records non-ready status, including budget/cancel.

But body/finalization code repeatedly special-cases only `InternalFailure`, and `finalize_with_normal_returns` maps unsettled publication with any other terminal to `Blocked`.

There is no single authoritative mapping:

~~~text
expression terminal
  -> callable terminal
  -> query terminal
~~~

### D. DB reconstructs the report

`db/query.rs::query_callable_body_with_requirement` constructs:

~~~rust
BudgetReport::new(BudgetKind::Steps, budget.max_steps, budget.max_steps)
~~~

for a budgeted callable.

This loses:

- original BudgetKind;
- exact `used`;
- source/work site;
- whether the budget terminal originated from relation/inference/coverage/etc.

Because `charge_step` fails only for `used > limit`, current `used == limit` output is demonstrably synthetic.

## Required design

### 1. Define a callable operational terminal sidecar

Preferred direction:

~~~rust
struct ObservedCallableAnalysis {
    analysis: CallableAnalysis,
    observations: ...,
    control: AnalysisControlReport,
}

enum AnalysisControlTerminal {
    None,
    Cancelled { ... },
    BudgetExceeded { report: BudgetReport, ... },
    InternalFailure { ... },
}
~~~

Exact private names are flexible.

Do **not** automatically put usage counters into `CallableAnalysis` fingerprints.

### 2. Centralize terminal precedence

Introduce one helper used by body analysis/finalization so every path agrees.

Required properties:

- `InternalFailure` never degrades to Blocked;
- BudgetExceeded never degrades to Blocked;
- Cancelled never degrades to Blocked;
- source invalidity remains distinct from resource terminal;
- if several operational terminals arise, precedence is deterministic and documented.

### 3. Make row solver return a controlled outcome

The authoritative row API must be able to return:

~~~text
Solved
Rejected(RecordRowFailure)
Cancelled
BudgetExceeded(BudgetReport)
InternalFailure, if applicable
~~~

Keep a bool/Result convenience wrapper only for callers that explicitly accept lossy policy; authoritative checker/inference code must not use it.

### 4. Preserve first failing report

The actual low-level report should survive to `QueryOutcome::BudgetExceeded`.

If later cleanup work also hits a limit, do not overwrite the original authoritative stop reason unless the resource model explicitly defines otherwise.

### 5. Diagnostic policy

A resource terminal may produce an analysis diagnostic/presentation, but it must not emit source diagnostics such as:

- kind mismatch;
- incompatible initializer;
- unsatisfied generic constraint;
- invalid enum requirement.

## Source anchors

- `types/outcome.rs::{BudgetReport,BudgetKind,QueryBudget}`
- `types/row_solver.rs::RecordRowSolver<TypeId>::unify`
- `checker/analysis.rs::{AnalysisStatus,CallableAnalysisStatus}`
- `checker/context.rs::record_terminal_status`
- `checker/context.rs::finalize_with_normal_returns`
- `checker/body.rs::ObservedCallableAnalysis`
- `checker/body.rs` statement/expression budget stops
- `db/query.rs::query_callable_body_with_requirement`

## Exact implementation sequence

1. Add tests that expose current row/callable terminal loss before changing types.
2. Add operational sidecar/report plumbing from CheckingContext/body to DB.
3. Replace ad-hoc callable terminal checks with central promotion.
4. Fix row outcome API and migrate authoritative consumers.
5. Remove DB report reconstruction.
6. Update presentation/metrics to read exact report.
7. Add negative tests proving resource terminals do not produce semantic rejection diagnostics.

## Tests

### Report exactness

With `QueryBudget::new(0)`, the first charged step should yield:

~~~text
BudgetReport { kind: Steps, limit: 0, used: 1 }
~~~

and that exact report must reach the query outcome.

With limit 10,000, a direct charge exhaustion regression must preserve `used > 10000`, not rewrite it to 10,000.

### Nested expression terminal

Force a relation/inference operation inside a body expression to exhaust before the next top-level body charge. Assert:

- expression status is BudgetExceeded;
- callable status/query outcome is BudgetExceeded;
- exact report preserved;
- no completed callable product publishes.

### Sequence publication interaction

Force a budget terminal while deferred publication is unsettled. Assert the callable remains BudgetExceeded rather than generic Blocked.

### Row solver

Zero budget and cancellation each retain their own terminal class.

## Acceptance

- No audited operational terminal becomes semantic mismatch.
- No callable query fabricates `BudgetReport(Steps,max,max)`.
- Exact terminal cause is available to opt.semantic.work-attribution-and-budget-diagnostics attribution.
- Completed semantic product fingerprints remain independent of incidental usage counts.
- Last-known-good/fail-closed publication behavior remains intact.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)
