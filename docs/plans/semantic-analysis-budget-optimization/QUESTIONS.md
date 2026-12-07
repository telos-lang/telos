# Open questions — semantic-analysis budget optimization

These questions are intentionally separated from settled decisions. Do not encode an answer in implementation merely because one local patch is convenient.

## Q1 — What should the root hard-work scope be?

Candidates include:

- one top-level semantic workspace update;
- one root SemanticDb request tree;
- one independently invoked public semantic service.

The hard authority must prevent nested/query decomposition from multiplying capacity while still allowing independent IDE requests to have usable fairness. opt.semantic.work-attribution-and-budget-diagnostics traces should quantify provider fan-out before finalizing the scope.

## Q2 — What is the hard-work unit after attribution?

The initial migration should keep existing unit charges at weight 1. After measurement, decide whether the hard ledger remains “semantic work units” or gains explicit dimensions for flow facts/search nodes.

Do not invent weights before corpus data exists.

## Q3 — Does a callable need a separate local step allowance after a root hard ledger exists?

A local callable allowance is useful for fairness and diagnostics, but it may be redundant if query-scoped controls and specialized search caps are sufficient. Measure large workspace behavior before making both limits permanent.

## Q4 — How should nested DB providers fork query scopes?

The operation must be explicit and share hard authority/cancellation. Open detail: whether child local usage rolls into a parent callable-local allowance in addition to the hard root.

## Q5 — What is the stable identity for an idempotent finite grant?

Potential ingredients:

- callable/body identity;
- source expression ID;
- `StaticIterationPathStep`;
- item-domain fingerprint.

The key must distinguish genuinely different unrolled semantic instances while remaining invariant across fixed-point probes of the same instance.

## Q6 — Should `CallableAnalysisStatus` carry `BudgetReport` directly?

The enum is currently `Copy` and participates in fingerprints/presentation/artifacts. Carrying a report directly risks making policy/usage detail semantic.

Preferred initial direction is an operational sidecar attached to `ObservedCallableAnalysis` / query execution. Verify whether any consumer requires exact report in the canonical analysis product before changing the enum.

## Q7 — What becomes of `QueryBudget.max_diagnostic_notes`?

No production enforcement was found. Determine whether a real diagnostic-explanation resource requirement exists.

If yes, define what constitutes a note and where it is charged. If no, remove the active limit while preserving any wire-compatibility enum tag needed for old artifacts.

## Q8 — Does query-owned `ResidualNodes` still have a production role?

`StaticEvaluator` correctly uses `StaticEvalBudget` for guest residuals. `StaticResidualStore` also accepts `QueryBudget` through `ResidualBudget`.

Audit non-test query-backed residual creation. Retain the dimension only if there is a distinct semantic/query construction domain that needs it.

## Q9 — How should flow-state work be bounded?

Options:

- charge the general hard ledger by bindings/fields/proof entries visited;
- add a dedicated flow-fact dimension;
- enforce memory/entry ceilings in addition to work.

opt.semantic.flow-state-work-and-memory-accounting measurement should drive the choice. Avoid arbitrary double charging.

## Q10 — Which relation convenience APIs remain public?

It may be useful to keep `is_subtype(...) -> bool` for isolated callers/tests. If retained, its name/docs must make the lossy default-policy nature unmistakable, and repository checks should prevent use in authoritative semantic modules.

## Q11 — How much of loop stabilization should reuse typed subanalysis?

opt.semantic.cfg-worklist-loop-fixed-point-analysis can reduce replay structurally; opt.semantic.probe-local-semantic-reuse can reuse expensive suboperations. Determine from attribution whether both are needed immediately or whether CFG transfer locality removes most duplication by itself.

## Q12 — What supported large-function envelope should become a release gate?

The initial opt.semantic.scaling-regression-and-qualification sizes are engineering probes, not language limits. Calibrate them from repository complexity percentiles plus synthetic headroom after the architecture fixes land.
