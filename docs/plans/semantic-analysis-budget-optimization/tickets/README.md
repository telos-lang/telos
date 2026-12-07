# SBUD ticket register

Status: source-verified planning decomposition.  
Verification snapshot: `feat/const-data@d505ef4f44935d0c05d6db693bd9029f4f41431a`.

## Ownership rule

SBUD owns semantic resource authority and budget correctness. It does not duplicate generic compiler optimization work already assigned to SCO/OPT.

| SBUD area | Existing implementation owner to reuse |
|---|---|
| inference scheduling | opt.semantic.inference-worklist-solver |
| relation memo/traversal | opt.semantic.relation-context-memoization / opt.semantic.borrowed-relation-views-and-scratch-elision |
| row transaction/normalization | opt.semantic.row-solver-transaction-journal / opt.semantic.row-normalization-and-lacks-index |
| substitution/projection reuse | opt.semantic.substitution-and-projection-rewrite-memoization |
| broad performance/allocation telemetry | opt.runtime.allocation-and-memory-observability / opt.runtime.observability-and-performance-qualification |
| static guest resource model | SEMA010 |

## Register

| ID | Broad issue | Priority | State | Dependencies |
|---|---|---:|---|---|
| [opt.semantic.preserve-resource-outcomes-and-budget-provenance](../../../workflow/tasks/closed/opt.semantic.preserve-resource-outcomes-and-budget-provenance.md) | End-to-end resource terminal/report preservation | P0 | Structural; release qualification pending | none |
| [opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes](../../../workflow/tasks/closed/opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes.md) | Root/query/algorithm scope and fresh authority escapes | P0 | Structural; release qualification pending | 001 |
| [opt.semantic.work-attribution-and-budget-diagnostics](../../../workflow/tasks/closed/opt.semantic.work-attribution-and-budget-diagnostics.md) | Charge attribution and exhaustion diagnostics | P0 | Structural; release qualification pending | 001; coordinate opt.runtime.allocation-and-memory-observability |
| [opt.semantic.cfg-worklist-loop-fixed-point-analysis](../../../workflow/tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md) | Executable CFG dirty-worklist loop stabilization | P0–P1 | PARTIAL; Rank 13 worklist slice landed, full transfer/publication acceptance open | 002, 003 |
| [opt.semantic.probe-local-semantic-reuse](../../../workflow/tasks/open/opt.semantic.probe-local-semantic-reuse.md) | Exact reuse across changed/unchanged loop probes | P1 | PARTIAL; opt.semantic.definitive-relation-scope/010 helper slices landed, broader probe reuse open | 003; uses opt.semantic.relation-context-memoization/007 |
| [opt.semantic.inference-relation-projection-proof-work](../../../workflow/tasks/open/opt.semantic.inference-relation-projection-proof-work.md) | Budget integration requirements for solver/proof optimizations | P1 | OPEN | 002, 003; uses SCO work |
| [opt.semantic.coverage-gadt-row-budget-scaling](../../../workflow/tasks/open/opt.semantic.coverage-gadt-row-budget-scaling.md) | Coverage/GADT search and row resource gates | P1 | OPEN | 001, 003 |
| [opt.semantic.flow-state-work-and-memory-accounting](../../../workflow/tasks/closed/opt.semantic.flow-state-work-and-memory-accounting.md) | Flow structural work + detached reconciliation | P0–P1 | Structural; release qualification pending | 002, 003 |
| [opt.semantic.finite-grants-and-static-budget-boundary](../../../workflow/tasks/open/opt.semantic.finite-grants-and-static-budget-boundary.md) | Repeated finite grants and static budget boundary | P0 | Partial; certification → opt.semantic.finite-grant-certification | 002 |
| [opt.semantic.scaling-regression-and-qualification](../../../workflow/tasks/open/opt.semantic.scaling-regression-and-qualification.md) | Scanner/scaling/cold-warm qualification | P0 | OPEN | instrumentation first |
| [opt.semantic.bounded-authoritative-relation-calls](../../../workflow/tasks/closed/opt.semantic.bounded-authoritative-relation-calls.md) | Unbounded boolean relation wrappers in authoritative code | P0 correctness | Structural; release qualification pending | 001, coordinate 002 |
| [opt.semantic.budget-dimension-ownership-and-enforcement](../../../workflow/tasks/open/opt.semantic.budget-dimension-ownership-and-enforcement.md) | Inert/ambiguous budget dimensions | P0–P1 policy | OPEN | 002, 003, 009 |

## Original recommended patch order

### Patch group 1 — correctness

1. opt.semantic.preserve-resource-outcomes-and-budget-provenance
2. opt.semantic.bounded-authoritative-relation-calls
3. opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes
4. opt.semantic.finite-grants-and-static-budget-boundary

These should be reviewable without changing solver algorithms or numeric defaults.

### Patch group 2 — measurement

5. opt.semantic.work-attribution-and-budget-diagnostics plus opt.runtime.allocation-and-memory-observability extensions
6. Baseline the monolithic scanner

### Patch group 3 — work removal

7. opt.semantic.cfg-worklist-loop-fixed-point-analysis
8. opt.semantic.probe-local-semantic-reuse
9. opt.semantic.inference-relation-projection-proof-work/007/008 according to measured hot paths

### Patch group 4 — policy closeout

10. opt.semantic.budget-dimension-ownership-and-enforcement
11. opt.semantic.scaling-regression-and-qualification final qualification

## Common invariants

- Resource/cancellation terminal states never become semantic refutation.
- Child work never silently mints hard capacity.
- Algorithm-local resets do not reset hard usage.
- Cache/memo state cannot change semantic truth.
- Probe products remain speculative until stable final publication.
- Guest static execution remains owned by StaticEvalBudget.
- No global budget increase counts as work removal.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../../semantic-compilation-next-wave/README.md) now records focused Rank 12–14 execution evidence. opt.semantic.cfg-worklist-loop-fixed-point-analysis and opt.semantic.probe-local-semantic-reuse remain partial for the broader acceptance criteria described in their tickets; opt.semantic.finite-grants-and-static-budget-boundary remains partial after the Rank 1 atomic-grant fix. opt.semantic.inference-relation-projection-proof-work/007/010/012 remain open. Historical findings and evidence retain their original date and scope; see each ticket and the next-wave verification matrix for current ownership and gates. No release benchmark is claimed here.
