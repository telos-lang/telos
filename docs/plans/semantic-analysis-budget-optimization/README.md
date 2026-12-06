# Semantic-analysis budget optimization

Status: **PARTIALLY IMPLEMENTED — current residual execution in next-wave program; historical audit below**  
Branch: `feat/const-data`  
Original source-audit base: `101106a3cfcef7a262f364a8bb674a501611ae40`  
Revalidated against branch state: `d505ef4f44935d0c05d6db693bd9029f4f41431a` on 2026-12-03  
Planning/source-equivalence checked through parent `39ca40ee14ec04ee667f58692b56f1d3bfaa2326`; intervening changes remained documentation-only.  
Source drift between the source-audit boundaries: **none in compiler/package source relevant to this plan; intervening changes are documentation-only**.

Parent optimization workspace: [`docs/plans/optimization/`](../optimization/README.md)  
Sibling implementation-decomposition workspace: [`docs/plans/semantic-compilation-optimization/`](../semantic-compilation-optimization/README.md)

## Mission

Make Telos semantic-analysis resource limits enforce **real bounded work** without making ordinary valid large functions depend on source-level helper extraction for additional quota.

The immediate incident is the monolithic CLI scanner in `packages/cli/src/scanner.telos`. The branch still contains one `scan` callable with:

- an outer argument loop;
- a grouped-short-option nested loop;
- a positional-rest nested loop;
- repeated `Option` / `Result` / enum matching;
- mutable flow-sensitive indices and mode flags;
- ordinary call, relation, pattern and inference work inside the loop.

The supplied local-worktree evidence shows that extracting long-option, short-option and positional handling into private helper callables makes the package check complete. That is useful code organization, but it also changes semantic resource geometry: helper bodies receive independent callable analysis and are no longer replayed inside the outer loop fixed point. **The compiler must not require that refactor merely to make valid source analyzable.**

## Why this is a separate plan

The broader semantic compilation plan already owns generic compiler efficiency:

- SCO-001/SCO-017 — inference worklist and provenance-local merge;
- SCO-003/SCO-004 — relation memoization and relation traversal;
- SCO-005/SCO-006/SCO-018 — row solver transaction, normalization/lacks indexing, and row-shape temporary reduction;
- SCO-007 — substitution/projection rewrite reuse;
- SCO-014 — allocation/work observability.

This SBUD workspace does **not** create competing solver implementations. It owns the cross-cutting resource contract those optimizations must obey:

1. exact preservation of `Cancelled` / `BudgetExceeded` terminal states;
2. non-bypassable parent resource authority;
3. explicit query/algorithm scope semantics;
4. removal of fresh-budget and boolean-relation escapes from authoritative semantic paths;
5. attribution of consumed work;
6. elimination of loop-probe work amplification;
7. accounting for flow work that the current step counter does not represent;
8. bounded, idempotent finite-work grants;
9. precise separation from SEMA010 `StaticEvalBudget`;
10. regression qualification on large and nested callables.

## Verified architecture findings

The current source establishes all of the following.

### 1. `QueryBudget` mixes policy, counters and memo-purity activity

`telos-semantic/src/types/outcome.rs::QueryBudget` is `Clone + Copy`. It contains policy limits and mutable usage counters in one value. The default step limit is 10,000.

`charge_step()` increments first and fails only when `steps_taken > max_steps`. Therefore a literal 10,000-step limit normally first fails at **10,001**. The observed callable report `used: 10000` is not an exact measurement of the failing charge: the callable DB boundary currently reconstructs a synthetic `(max_steps, max_steps)` report after the detailed report has been lost.

### 2. Checker suboperations share one budget only while they stay inside `CheckerControl`

`checker/context.rs::CheckerControl` stores a `QueryBudget` behind `Rc<RefCell<_>>` and shares the cancellation token. Flow probes deliberately clone this control, so their ordinary checker work consumes the same ledger.

That guarantee ends when code calls a convenience API that creates its own `QueryBudget::default()` or `CancellationToken::new()`, or when a DB/provider boundary copies the `QueryBudget` value.

### 3. Loop stabilization re-runs source semantic analysis

`checker/loop_analysis.rs::solve_loop_header` runs up to eight normal fixed-point probes, can perform an additional exhaustion probe, and callers perform a final authoritative pass. `while`, `while let` and `for` callbacks re-run normal expression/body semantic analysis during those probes.

Nested loops therefore amplify semantic work. The exact scanner multiplier is not yet measured; SBUD-003 owns that evidence.

### 4. CFG transfer execution remains incomplete

`checker/flow/graph.rs::FlowGraph` already records `LoopHeader`, `BackEdge`, `Break`, `Continue`, branch and join topology. It also has a graph worklist for reachability.

Rank 13 added executable transfer attachments keyed by `FlowNodeId` and dirty-worklist machinery. The production loop path still runs the source-level probe callback, so the graph is not yet the authoritative loop transfer engine. SBUD-004 continues this existing graph rather than adding a parallel CFG.

### 5. Flow join has both unmetered structural work and detached relation work

`FlowState::join_with_hierarchy` / `widen_loop_state_with_hierarchy` scan and clone bindings, fields, facts and proofs without receiving `CheckerControl`.

More importantly, they call `checker::binding::reconcile_binding_contract`, which calls the explicitly unbounded convenience `types::relation::check_knowledge_against_type`. That wrapper constructs a fresh default query budget and cancellation token. Thus loop convergence can perform relation work **outside the parent step ledger and outside parent cancellation**.

### 6. Boolean `is_subtype` is unsafe for authoritative production checking

`types::relation::is_subtype` creates a fresh budget/token and returns only `.is_proven()`. Budget exhaustion, cancellation, blocked relations and internal failures all become `false`.

Current production uses include flow transfer, trait generic constraints, impl/conformance applicability, enum requirement return compatibility, associated/GADT owner compatibility and sequence literal validation. Some of those callers turn `false` into semantic rejection diagnostics or `NotApplicable`.

This also violates an already documented semantic-authority requirement in the SEMA002 implementation record: production checker transfer must use the caller's real bounded control, and non-proven outcomes must not be coerced to refutation.

### 7. Resource terminals can lose classification before the callable query boundary

Expression-level `AnalysisStatus` preserves `BudgetExceeded(BudgetReport)`. `CheckingContext::record_terminal_status` can retain budget/cancellation states.

But `CallableAnalysisStatus::BudgetExceeded` carries no report, body finalization only specially promotes `InternalFailure`, and unsettled sequence publication maps non-internal terminal status to generic `Blocked`. The DB then reconstructs a generic Steps report.

SBUD-001 therefore owns end-to-end **expression → callable → query** terminal preservation, not just report formatting.

### 8. Finite static iteration can grant repeatedly during convergence

The finite exact `for` path calls `grant_steps(exact_items.len() * STATIC_ITERATION_STEPS_PER_ITEM)` inside the `evaluate_step` closure. That same closure is invoked by speculative fixed-point probes and by the final pass.

The same static iteration site can therefore increase `max_steps` repeatedly as a function of convergence pass count. This is a verified policy defect, not merely a theoretical risk.

### 9. `max_diagnostic_notes` is configured but not enforced

`QueryBudget` defaults `max_diagnostic_notes` to 32 and `BudgetKind` exposes `DiagnosticNotes`, but the audited production source has no read/charge of `max_diagnostic_notes`.

A configured limit must either have a defined owner/scope/charge path or be retired from the active query policy. SBUD-012 owns the full dimension inventory.

### 10. Static guest resource accounting remains separate

SEMA010 established `StaticEvalBudget` for guest fuel, semantic bytes, static call depth and guest residual construction. `StaticEvaluator` uses its `static_budget` for residual interning.

The shared `StaticResidualStore` also supports `QueryBudget` through the `ResidualBudget` abstraction for query-backed residual operations. That dual abstraction must be documented by domain, not collapsed into one budget. SBUD-009/SBUD-012 own boundary verification; SEMA010 remains authoritative for guest execution.

## Reading order

1. [Status](STATUS.md)
2. [Decisions](DECISIONS.md)
3. [Open questions](QUESTIONS.md)
4. [Architecture audit](analysis/semantic-budget-architecture-audit.md)
5. [Budget/call-site inventory](analysis/budget-callsite-inventory.md)
6. [Verified source map](analysis/source-map.md)
7. [Target resource model](architecture/resource-model.md)
8. [Verification matrix](verification/budget-verification-matrix.md)
9. [Consistency/source verification](verification/consistency-audit.md)
10. [Ticket register](tickets/README.md)
11. Individual SBUD tickets in dependency order

## Ticket register

| ID | Issue | Priority | Primary ownership |
|---|---|---:|---|
| [SBUD-001](../../workflow/tasks/closed/semantic-analysis-budget-optimization/SBUD-001-preserve-resource-outcomes-and-budget-provenance.md) | Preserve resource terminals and exact provenance end-to-end | P0 | SBUD |
| [SBUD-002](../../workflow/tasks/closed/semantic-analysis-budget-optimization/SBUD-002-budget-ownership-scopes-and-fresh-budget-escapes.md) | Define hard authority/query scope and close fresh-budget escapes | P0 | SBUD |
| [SBUD-003](../../workflow/tasks/closed/semantic-analysis-budget-optimization/SBUD-003-semantic-work-attribution-and-budget-diagnostics.md) | Attribute charged work and produce actionable exhaustion reports | P0 | SBUD + SCO-014/OPT-010 |
| [SBUD-004](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-004-cfg-worklist-loop-fixed-point-analysis.md) | Replace whole-loop semantic replay with dirty CFG transfer | P0–P1 | SBUD flow architecture |
| [SBUD-005](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-005-probe-local-semantic-reuse.md) | Reuse invariant semantic subwork across loop probes | P1 | SBUD integration; reuse SCO caches |
| [SBUD-006](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md) | Resource-contract requirements for solver/proof optimizations | P1 | SCO-001/003/004/007/017 implementation |
| [SBUD-007](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-007-coverage-gadt-row-budget-scaling.md) | Coverage/GADT budget scaling; row resource gates | P1 | SBUD; row algorithms SCO-005/006/018 |
| [SBUD-008](../../workflow/tasks/closed/semantic-analysis-budget-optimization/SBUD-008-flow-state-work-and-memory-accounting.md) | Bound flow-state structural work and detached reconciliation | P0–P1 | SBUD |
| [SBUD-009](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-009-finite-grants-and-static-budget-boundary.md) | Make finite grants idempotent and preserve StaticEvalBudget ownership | P0 | SBUD + SEMA010 boundary |
| [SBUD-010](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-010-scaling-regression-and-qualification.md) | Large-function/scaling/cold-warm qualification | P0 | SBUD + OPT-010 |
| [SBUD-011](../../workflow/tasks/closed/semantic-analysis-budget-optimization/SBUD-011-bounded-authoritative-relation-calls.md) | Remove boolean/unbounded relation wrappers from authoritative paths | P0 correctness | SBUD |
| [SBUD-012](../../workflow/tasks/open/semantic-analysis-budget-optimization/SBUD-012-budget-dimension-ownership-and-enforcement.md) | Give every budget dimension an owner, scope and enforcement path | P0–P1 policy | SBUD |

## Original implementation order

**First correction batch:** SBUD-001, SBUD-002, SBUD-011, SBUD-009. These are correctness/resource-authority defects and should not wait for performance tuning.

**Measurement batch:** SBUD-003 plus the relevant SCO-014 counters. Measure the original scanner before restructuring loop analysis.

**Work-removal batch:** SBUD-004 and SBUD-005, consuming SCO-001/SCO-003/SCO-007 mechanisms rather than duplicating them.

**Specialized scaling batch:** SBUD-006, SBUD-007 and SBUD-008 according to measured dominance.

**Policy cleanup and qualification:** SBUD-012 and SBUD-010. Threshold recalibration is allowed only after structural work removal and complete resource ownership are demonstrated.

## Non-goals

- Raising the global 10,000-step default as the primary fix.
- Requiring users to split functions to obtain more quota.
- Resetting the parent hard ledger inside loops or solver subproblems.
- A second semantic DB, second relation memo, second inference worklist or second observability framework.
- Merging `StaticEvalBudget` guest fuel into semantic query steps.
- Treating budget exhaustion, cancellation, blocked proof, or internal failure as semantic refutation.
- Making `docs/plans/` a competing implementation lifecycle authority. Accepted execution work should be promoted/linked into `docs/implementation/`.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records current focused slices. SBUD-004 and SBUD-005 remain partial: Rank 13 supplies worklist machinery, and Ranks 12/14 supply exact relation and helper reuse, while their broader transfer, publication, changing-input, and scanner criteria remain open. SBUD-009 remains partial after the Rank 1 atomic-grant fix; SBUD-006/007/010/012 remain open. Historical findings retain their original scope. See the ticket register and next-wave verification matrix for current ownership. No release benchmark is claimed here.
