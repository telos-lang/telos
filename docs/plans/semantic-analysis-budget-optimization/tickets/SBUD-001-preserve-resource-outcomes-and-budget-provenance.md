# SBUD-001 — Preserve resource outcomes and exact budget provenance

Priority: **P0 correctness**  
State: OPEN  
Depends on: none  
Coordinates: SBUD-002, SBUD-003

## Problem

Resource exhaustion is represented accurately in many low-level outcome types, but two current paths lose correctness-critical information.

First, **telos-semantic/src/types/row_solver.rs:451-468** defines RecordRowSolver<TypeId>::unify as a convenience API that creates a fresh QueryBudget/CancellationToken and maps:

~~~text
ControlFailure::Cancelled
ControlFailure::Budget(_)
~~~

to:

~~~text
RecordRowFailure::KindMismatch
~~~

A resource failure is not proof that two rows have incompatible kinds. This conversion can manufacture a semantic rejection.

Second, callable-level budget provenance is lost. **checker/analysis.rs::CallableAnalysisStatus** stores only BudgetExceeded with no report. **checker/body.rs** can receive a concrete BudgetReport while analyzing statements or expression bodies, but **db/query.rs:6680+** reconstructs:

~~~text
BudgetReport(Steps, budget.max_steps, budget.max_steps)
~~~

instead of returning the originating report.

The result is a diagnostic that identifies a generic step-limit failure but not the actual budget dimension or used count that caused the callable to stop.

## Required implementation

### 1. Preserve resource terminal classes

Audit every conversion from controlled solver/relation/projection results into domain errors. At minimum fix RecordRowSolver<TypeId>::unify so Cancelled and BudgetExceeded remain distinct terminal outcomes.

Preferred direction: replace the convenience Result<(), RecordRowFailure> API with an outcome that can represent:

- Solved/success,
- semantic row rejection,
- Cancelled,
- BudgetExceeded(BudgetReport),
- InternalFailure where applicable.

If source compatibility requires a narrow wrapper, keep the controlled API authoritative and make the narrow wrapper unavailable to semantic checker paths that need sound outcome distinction.

### 2. Preserve the originating BudgetReport

Do not reconstruct a generic report at the DB boundary.

Preferred designs, in order:

1. Add an operational sidecar to ObservedCallableAnalysis carrying the exact terminal control report while leaving canonical CallableAnalysisStatus compact.
2. Alternatively, carry BudgetReport in CallableAnalysisStatus::BudgetExceeded if fingerprint/publication rules can prove that operational thresholds will not contaminate semantic product identity.

The sidecar is preferred because query budget policy is operational; changing a resource threshold should not by itself alter the semantic fingerprint of a completed result.

### 3. Preserve source/phase attribution

When the checker first observes the terminal resource failure, retain:

- BudgetReport,
- current query/callable,
- semantic work category when SBUD-003 is available,
- source range or expression/statement identity,
- loop/probe scope if present.

### 4. Maintain fail-closed behavior

Budget exhaustion must still prevent incomplete callable analysis from publication. The fix is not permission to continue and synthesize Unknown as if analysis completed.

## Source anchors

- **telos-semantic/src/types/outcome.rs** — BudgetReport, BudgetKind, BlockReason::BudgetExceeded, RelationOutcome::BudgetExceeded.
- **telos-semantic/src/checker/analysis.rs:20-31** — expression AnalysisStatus already carries BudgetReport.
- **checker/analysis.rs:711-720** — callable status loses it.
- **checker/body.rs:575-583 and 689-697** — concrete report is available at callable-body charge sites.
- **telos-semantic/src/db/query.rs:6680-6692** — report reconstruction.
- **telos-semantic/src/types/row_solver.rs:451-468** — resource terminal collapsed to KindMismatch.
- **telos-semantic/src/diagnostic_presentation.rs** and **presentation.rs** — presentation already distinguishes budget/cancel outcomes.

## Tests

1. Force row unification to exhaust a zero-step budget. Assert the result is BudgetExceeded, never KindMismatch.
2. Cancel row solving. Assert Cancelled remains distinct.
3. Force a callable to exhaust a non-Steps local dimension where possible; verify the exact report reaches the query boundary.
4. Force Steps exhaustion at used = limit + 1 and verify the original used value is retained rather than rewritten to max/max.
5. Verify a budgeted/cancelled candidate does not replace the last-known-good snapshot.
6. Verify diagnostics/presentation preserve stable classification and source location.

## Acceptance

- No operational terminal state is converted into semantic mismatch in audited semantic code.
- QueryOutcome::BudgetExceeded contains the originating report.
- Callable failure diagnostics can identify the exact originating source site once SBUD-003 lands.
- Existing fail-closed publication and last-known-good snapshot tests continue to pass.
