---
ticket_code: T0089
---

# opt.semantic.budget-dimension-ownership-and-enforcement — Give every budget dimension an explicit owner, scope and enforcement path

Priority: **P0–P1 policy correctness**  
State: OPEN  
Depends on: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.work-attribution-and-budget-diagnostics, opt.semantic.finite-grants-and-static-budget-boundary  
Coordinates: SEMA010 and artifact compatibility

## Problem

`BudgetKind` is a shared reporting vocabulary, while `QueryBudget` owns only some dimensions. Current source also contains an inert configured field.

Without an inventory, “budget” can mean different authority/scopes in different subsystems.

## Verified dimension table

| Kind | Active authority | Current scope | Finding |
|---|---|---|---|
| Steps | QueryBudget | cumulative in one live budget instance | enforced; copied/fresh authority problem |
| RelationPairs | QueryBudget | one top-level relation after reset | enforced |
| SccIterations | QueryBudget | one inference/fixed-point solve after reset | enforced |
| TypeDepth | QueryBudget | recursive relation/GADT depth | enforced |
| DiagnosticNotes | QueryBudget field + BudgetKind | none found | **configured but not enforced** |
| ResidualNodes | QueryBudget and StaticEvalBudget adapters | query-backed or guest static domain | two valid-looking owners need explicit domain contract |
| StaticFuel | StaticEvalBudget | static evaluation root | enforced by SEMA010 |
| StaticSemanticBytes | StaticEvalBudget | static evaluation root | enforced by SEMA010 |
| StaticCallDepth | StaticEvalBudget | static evaluation root | enforced by SEMA010 |

## Required per-dimension contract

Every active dimension must document:

1. semantic/resource purpose;
2. authority owner;
3. root/query/algorithm scope;
4. when it resets;
5. exact charge/check sites;
6. overflow handling;
7. cancellation interaction;
8. terminal report mapping;
9. observability counter;
10. focused test.

## DiagnosticNotes decision

No production read of `max_diagnostic_notes` was found.

Choose one:

### Implement

Only if there is a real requirement for bounding diagnostic explanation/note construction. Define what one “note” is and ensure truncation does not alter semantic diagnostics incorrectly.

### Retire active query field

If no requirement exists:

- remove `max_diagnostic_notes` from live query policy;
- decide whether `BudgetKind::DiagnosticNotes` must remain as a historical/wire-compatible tag;
- update artifact mappings compatibly;
- add migration tests if serialized artifacts can contain the tag.

Do not keep a fake safety limit.

## ResidualNodes decision

`static_eval/residual.rs::ResidualBudget` supports both QueryBudget and StaticEvalBudget.

Current static evaluator paths use `StaticEvalBudget`, matching SEMA010.

Audit all non-test QueryBudget residual-store consumers. Then:

- document a distinct query-semantic residual domain if one exists; or
- retire QueryBudget residual-node state if it is historical/test-only.

Do not merge guest static residual accounting into QueryBudget.

## Steps decision after work removal

Only after opt.semantic.work-attribution-and-budget-diagnostics/004/008:

- evaluate distribution of root/query Steps;
- decide whether baseline local allowance stays 10,000;
- decide whether a separate root hard limit is larger/different;
- record p50/p95/p99 and stress-envelope work.

Numeric calibration belongs here/qualification, not early patches.

## Flow work dimension

Use opt.semantic.flow-state-work-and-memory-accounting data to decide whether flow entry visits join Steps or receive a dedicated dimension.

Document the choice to avoid future “unmetered because not a type relation” gaps.

## Artifact/report compatibility

`BudgetKind` maps into artifact/presentation representations. Any variant removal/renaming requires compatibility review.

Prefer keeping stable report tags when cheap, even if an old kind is no longer emitted, rather than breaking artifact decode casually.

## Tests

For every active dimension:

- exactly at limit succeeds if specified;
- first excess produces exact `used`;
- overflow fails closed;
- reset applies only to correct local scope;
- hard authority remains monotonic;
- report round-trips through presentation/artifact path where serialized.

## Acceptance

- No configured limit lacks enforcement.
- No enforced work lacks a documented authority/scope.
- Static/query dimensions are unambiguous.
- Numeric defaults are justified by post-optimization evidence.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../../plans/semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [opt.semantic.remaining-budget-coverage](opt.semantic.remaining-budget-coverage.md), [opt.semantic.finite-grant-certification](opt.semantic.finite-grant-certification.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
