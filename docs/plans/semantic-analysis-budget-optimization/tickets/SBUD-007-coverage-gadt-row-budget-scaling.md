# SBUD-007 — Bound and optimize coverage, GADT and row structural searches

Priority: **P1**  
State: OPEN  
Depends on: SBUD-001, SBUD-003  
Coordinates: OPT-005 finite-enum work, SBUD-006

## Problem

Pattern-heavy semantic analysis has several independent bounded searches that debit QueryBudget.

### Coverage

**checker/coverage/usefulness.rs** charges per usefulness/search state and residual work. **coverage/inhabitation.rs** charges per visited type/domain node. **checker/expression.rs::synthesize_match_expr** processes each arm, computes usefulness, summarizes the pattern and then summarizes the residual.

The repository already contains PlainEnumResidual optimization for wide plain enums. The remaining shape space includes payload variants, nested patterns, or-patterns, guards, recursive data and generic/GADT cases.

### GADT proof

**checker/gadt_proof.rs** calls control.charge_step during local proof recursion and separately checks max_type_depth.

### Row solver

Controlled row APIs accept QueryBudget/CancellationToken. The convenience TypeId unifier currently creates fresh control and collapses resource failure; SBUD-001 owns that correctness fix. This ticket owns scaling and work reuse after terminal semantics are corrected.

## Required implementation

### Coverage

- Instrument classify_arm, summarize_pattern, summarize_residual and inhabitation separately.
- Determine whether residual summarization after every arm revisits unchanged space.
- Extend incremental residual representations to additional safe shapes only when exactness is proven.
- Cache domain decomposition for the same canonical subject within one coverage engine/query.
- Preserve deterministic witnesses and arm-order diagnostics.

### GADT

- Memo recursive local unification/proof subproblems under exact local-rigid/case context.
- Keep rigid/flexible identity and existential scope in the key.
- Maintain type-depth and parent hard budget checks.

### Rows

- Avoid cloning/scanning row state more than required by transactional solve semantics.
- Use changed-root worklists for row equations where possible.
- Keep occurs checks and open-tail dependencies sound.
- Never turn resource exhaustion into KindMismatch/ordinary incompatibility.

## Source anchors

- **checker/coverage/usefulness.rs:217+** — CoverageEngine::classify_arm.
- **checker/coverage/usefulness.rs:495+** — summarize_residual.
- **checker/coverage/usefulness.rs:714-715** — usefulness search step charge.
- **checker/coverage/usefulness.rs:1523-1528** — charge_search_work.
- **checker/coverage/inhabitation.rs:54-78** — per-node work.
- **checker/expression.rs:9176+** — match analysis arm loop.
- **checker/gadt_proof.rs:67-73** — local proof control.
- **types/row_solver.rs:451-468** — convenience unifier and current terminal collapse.
- **checker/row_inference.rs** — inference-facing row integration.

## Stress cases

Coverage series:

- 32/128/512 plain enum cases;
- payload enums;
- nested tuple/product patterns;
- or-patterns;
- guarded arms;
- uninhabited variants;
- recursive shapes;
- GADT-refined arms.

Row series:

- field count;
- open-tail chain length;
- number of row variables;
- shared ancestor dependencies;
- occurs-check adversaries.

## Acceptance

- Plain-enum regression remains fast and correct.
- Non-plain cases have explicit bounded behavior and attributable search counts.
- Doubling arm/field count does not unexpectedly square work for shapes with an incremental representation.
- GADT/row resource exhaustion remains operational, not semantic rejection.
- Pattern witnesses, redundancy/impossibility diagnostics and branch refinements are unchanged.
