# Semantic-analysis budget optimization

Status: OPEN  
Branch audited: **feat/const-data**  
Audit base: **101106a3cfcef7a262f364a8bb674a501611ae40** (2026-12-03)  
Scope: semantic query resource accounting, large-function scaling, fixed-point analysis, and correctness of budget/cancellation outcomes.

## Goal

Make semantic-analysis budgets enforce real resource safety without turning ordinary valid large functions into compiler failures or requiring source-level helper extraction merely to obtain additional analysis quota.

The immediate reproducer is the pre-split CLI scanner in **packages/cli/src/scanner.telos**. The local worktree evidence supplied with this plan reports that the package passes after long-option, short-option, and positional work is extracted into helpers. That split is useful source organization, but architecturally it also partitions one callable budget into several callable queries and removes nested semantic work from the outer loop's fixed-point replay. The compiler must not depend on such manual partitioning for valid source.

## Architectural findings

1. **QueryBudget.max_steps is a shared aggregate counter inside a CheckerControl.** The default is 10,000 steps. Relation checks, inference, projection normalization, coverage search, GADT proof, row solving and other semantic operations debit this counter.
2. **Loop analysis re-runs semantic analysis.** The loop solver in **checker/loop_analysis.rs** invokes a source-level probe callback up to eight fixed-point rounds, may run one extra exhaustion probe, and callers then perform a final real pass. Nested loops can therefore multiply semantic work.
3. **Resource accounting changes at boundaries.** Checker suboperations share an Rc-backed budget, while QueryBudget itself is Copy and DB/provider or convenience APIs can receive or create independent copies. Several production paths create fresh QueryBudget/CancellationToken values.
4. **Budget provenance is partially lost.** CallableAnalysisStatus has only a marker for budget exhaustion; **db/query.rs** reconstructs a generic Steps report at the DB boundary instead of preserving the originating BudgetReport.
5. **At least one operational outcome is collapsed into a semantic mismatch.** **types/row_solver.rs::RecordRowSolver<TypeId>::unify** maps cancellation and budget exhaustion to RecordRowFailure::KindMismatch.
6. **The step counter is not a complete resource bound.** FlowState join/widen/fixpoint-key work can scan and clone substantial state without charging semantic steps.
7. **Finite work can enlarge max_steps.** Static exact iteration calls QueryBudget::grant_steps. That is a legitimate concept only if it remains bounded by a separate hard authority and is attributable.
8. **Static guest execution already has a separate resource architecture.** SEMA010 established StaticEvalBudget. This plan must preserve that separation and only repair query-budget ownership/cancellation around static semantic work.

## Decisions

- Do not solve the incident by globally raising 10,000.
- Do not reset the parent step budget at each nested loop.
- Keep algorithm-local limits such as relation-pair, type-depth and SCC-iteration limits.
- Preserve fail-closed publication: budgeted/cancelled work never becomes authoritative semantic success.
- Move cyclic flow toward CFG dirty-worklist propagation and reuse semantic work whose exact inputs did not change.
- Keep a hard parent resource authority, but make work categories and sub-scopes observable.
- Calibrate thresholds only after repeated work is removed and a scaling corpus exists.

## Ticket register

| ID | Ticket | Priority | Depends on |
|---|---|---:|---|
| [SBUD-001](tickets/SBUD-001-preserve-resource-outcomes-and-budget-provenance.md) | Preserve resource outcomes and exact budget provenance | P0 correctness | none |
| [SBUD-002](tickets/SBUD-002-budget-ownership-scopes-and-fresh-budget-escapes.md) | Define budget ownership/scope and eliminate fresh-budget escapes | P0 architecture | SBUD-001 |
| [SBUD-003](tickets/SBUD-003-semantic-work-attribution-and-budget-diagnostics.md) | Add per-phase/per-site work attribution and actionable exhaustion diagnostics | P0 measurement | SBUD-001, coordinate OPT-010 |
| [SBUD-004](tickets/SBUD-004-cfg-worklist-loop-fixed-point-analysis.md) | Replace whole-loop source replay with CFG dirty-worklist fixed points | P0-P1 | SBUD-002, SBUD-003 |
| [SBUD-005](tickets/SBUD-005-probe-local-semantic-reuse.md) | Reuse flow-invariant semantic work across probes | P1 | SBUD-003; coordinate SBUD-004 |
| [SBUD-006](tickets/SBUD-006-inference-relation-projection-proof-work.md) | Reduce redundant inference/relation/projection/proof work | P1 | SBUD-003; coordinate OPT-006 |
| [SBUD-007](tickets/SBUD-007-coverage-gadt-row-budget-scaling.md) | Bound and optimize coverage, GADT and row structural searches | P1 | SBUD-001, SBUD-003 |
| [SBUD-008](tickets/SBUD-008-flow-state-work-and-memory-accounting.md) | Account for unmetered flow-state CPU/memory work | P1 | SBUD-003, SBUD-004 |
| [SBUD-009](tickets/SBUD-009-finite-grants-and-static-budget-boundary.md) | Formalize finite grants and preserve the StaticEvalBudget boundary | P0-P1 | SBUD-002; coordinate SEMA010 |
| [SBUD-010](tickets/SBUD-010-scaling-regression-and-qualification.md) | Build scaling, cold/warm parity and regression gates | P0 qualification | all implementation tickets as applicable |

Detailed root-cause evidence is in [analysis/semantic-budget-architecture-audit.md](analysis/semantic-budget-architecture-audit.md).

## Relationship to existing optimization work

This plan is a focused child of the broader compiler optimization program:

- **docs/plans/optimization/tickets/OPT-005** owns cross-query incremental locality and replay.
- **OPT-006** owns generic inference/proof optimization generally; SBUD-006 narrows that work to budgeted within-query repetition and resource behavior.
- **OPT-010** owns general performance qualification and observability; SBUD-003 adds the semantic-budget-specific attribution needed to diagnose an exhaustion.
- **docs/implementation/SEMA010-static-evaluation-budget/** is complete and owns guest static fuel/memory semantics. SBUD-009 must not merge guest fuel back into QueryBudget.

## Execution order

Start SBUD-001, SBUD-002 and SBUD-003 first. SBUD-001 closes correctness/provenance holes; SBUD-002 establishes who owns resource authority; SBUD-003 produces the evidence required to rank the remaining work.

Then implement SBUD-004 and SBUD-005 as the primary large-function scaling correction. SBUD-006, SBUD-007 and SBUD-008 can proceed in parallel when attribution identifies meaningful cost. SBUD-009 is a policy hardening task that should land before any threshold recalibration. SBUD-010 owns final acceptance and is updated throughout the work.

## Non-goals

- No source-level CLI refactor is required by this plan.
- No global budget increase is counted as an optimization.
- No duplicate semantic database or incremental scheduler.
- No replacement of SEMA010 StaticEvalBudget.
- No global memo cache without exact dependency authority.
- No weakening of semantic soundness, cancellation, proof completeness or cold/incremental agreement.
