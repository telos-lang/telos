# SBUD ticket register

Status: source-verified planning decomposition.  
Verification snapshot: `feat/const-data@d505ef4f44935d0c05d6db693bd9029f4f41431a`.

## Ownership rule

SBUD owns semantic resource authority and budget correctness. It does not duplicate generic compiler optimization work already assigned to SCO/OPT.

| SBUD area | Existing implementation owner to reuse |
|---|---|
| inference scheduling | SCO-001 |
| relation memo/traversal | SCO-003 / SCO-004 |
| row transaction/normalization | SCO-005 / SCO-006 |
| substitution/projection reuse | SCO-007 |
| broad performance/allocation telemetry | SCO-014 / OPT-010 |
| static guest resource model | SEMA010 |

## Register

| ID | Broad issue | Priority | State | Dependencies |
|---|---|---:|---|---|
| [SBUD-001](SBUD-001-preserve-resource-outcomes-and-budget-provenance.md) | End-to-end resource terminal/report preservation | P0 | OPEN | none |
| [SBUD-002](SBUD-002-budget-ownership-scopes-and-fresh-budget-escapes.md) | Root/query/algorithm scope and fresh authority escapes | P0 | OPEN | 001 |
| [SBUD-003](SBUD-003-semantic-work-attribution-and-budget-diagnostics.md) | Charge attribution and exhaustion diagnostics | P0 | OPEN | 001; coordinate SCO-014 |
| [SBUD-004](SBUD-004-cfg-worklist-loop-fixed-point-analysis.md) | Executable CFG dirty-worklist loop stabilization | P0–P1 | OPEN | 002, 003 |
| [SBUD-005](SBUD-005-probe-local-semantic-reuse.md) | Exact reuse across changed/unchanged loop probes | P1 | OPEN | 003; uses SCO-003/007 |
| [SBUD-006](SBUD-006-inference-relation-projection-proof-work.md) | Budget integration requirements for solver/proof optimizations | P1 | OPEN | 002, 003; uses SCO work |
| [SBUD-007](SBUD-007-coverage-gadt-row-budget-scaling.md) | Coverage/GADT search and row resource gates | P1 | OPEN | 001, 003 |
| [SBUD-008](SBUD-008-flow-state-work-and-memory-accounting.md) | Flow structural work + detached reconciliation | P0–P1 | OPEN | 002, 003 |
| [SBUD-009](SBUD-009-finite-grants-and-static-budget-boundary.md) | Repeated finite grants and static budget boundary | P0 | OPEN | 002 |
| [SBUD-010](SBUD-010-scaling-regression-and-qualification.md) | Scanner/scaling/cold-warm qualification | P0 | OPEN | instrumentation first |
| [SBUD-011](SBUD-011-bounded-authoritative-relation-calls.md) | Unbounded boolean relation wrappers in authoritative code | P0 correctness | OPEN | 001, coordinate 002 |
| [SBUD-012](SBUD-012-budget-dimension-ownership-and-enforcement.md) | Inert/ambiguous budget dimensions | P0–P1 policy | OPEN | 002, 003, 009 |

## Recommended patch order

### Patch group 1 — correctness

1. SBUD-001
2. SBUD-011
3. SBUD-002
4. SBUD-009

These should be reviewable without changing solver algorithms or numeric defaults.

### Patch group 2 — measurement

5. SBUD-003 plus SCO-014 extensions
6. Baseline the monolithic scanner

### Patch group 3 — work removal

7. SBUD-004
8. SBUD-005
9. SBUD-006/007/008 according to measured hot paths

### Patch group 4 — policy closeout

10. SBUD-012
11. SBUD-010 final qualification

## Common invariants

- Resource/cancellation terminal states never become semantic refutation.
- Child work never silently mints hard capacity.
- Algorithm-local resets do not reset hard usage.
- Cache/memo state cannot change semantic truth.
- Probe products remain speculative until stable final publication.
- Guest static execution remains owned by StaticEvalBudget.
- No global budget increase counts as work removal.
