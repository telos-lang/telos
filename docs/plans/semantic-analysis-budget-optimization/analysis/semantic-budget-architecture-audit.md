# Semantic budget architecture audit

Original source audit base: `feat/const-data@101106a3cfcef7a262f364a8bb674a501611ae40`  
Revalidated source snapshot: `feat/const-data@d505ef4f44935d0c05d6db693bd9029f4f41431a`  
Revalidation result: compiler/package source relevant to this plan is unchanged; intervening commits are documentation-only.

## 1. Executive diagnosis

The CLI scanner incident is a genuine compiler architecture problem, but “the function needs more than 10,000 steps” is too coarse a diagnosis.

The current failure emerges from four interacting properties:

1. one shared `Steps` counter inside a `CheckerControl`;
2. source-level semantic re-analysis during loop fixed-point probes;
3. expensive relation/inference/coverage/proof operations charged into that shared pool;
4. several escape paths that create fresh budgets/tokens outside the shared control.

The first two make valid large functions vulnerable to artificial replay cost. The fourth means the current step count is not even a complete upper bound on semantic work.

The correct program is therefore:

~~~text
preserve exact operational outcomes
  -> make resource authority explicit and non-bypassable
  -> instrument actual work
  -> remove loop/source replay
  -> reuse exact invariant subwork
  -> calibrate policy from measured workloads
~~~

Raising the default before those changes would hide both overcharging and under-accounting.

## 2. What the scanner helper split proves—and what it does not

The branch's `packages/cli/src/scanner.telos::scan` performs:

- outer token traversal;
- long-option parsing and option-mode matching;
- grouped short-option traversal;
- positional lookup;
- rest-positional traversal;
- repeated result/option matching and state mutation.

The supplied local worktree split extracted long-option, short-option and positional work into private helpers and made the CLI package check pass.

That observation supports two hypotheses:

### H1 — callable quota partitioning matters

Each helper becomes a separate callable query with its own current `QueryBudget` value.

### H2 — fixed-point replay shape matters

The outer loop no longer contains the nested helper body syntax, so its probes analyze a call site rather than replaying all nested implementation work.

It does **not** establish:

- which semantic category was dominant;
- exact number of outer/nested probe evaluations;
- whether 10,000 is a good final default;
- that invalidation/recomputation across SemanticDb was the cause.

opt.semantic.work-attribution-and-budget-diagnostics instrumentation is required before assigning percentages.

## 3. QueryBudget semantics today

`telos-semantic/src/types/outcome.rs::QueryBudget` contains both configured maxima and mutable usage. It derives `Clone, Copy`.

Default limits:

| Dimension | Default |
|---|---:|
| Steps | 10,000 |
| RelationPairs | 1,000 |
| SccIterations | 100 |
| TypeDepth | 128 |
| DiagnosticNotes | 32 |
| ResidualNodes | 10,000 |

### Steps

`charge_step` increments `steps_taken` and fails when `steps_taken > max_steps`.

Therefore:

~~~text
limit = 10,000
charges 1..10,000 = admitted
charge 10,001       = BudgetExceeded(Steps, 10,000, 10,001)
~~~

unless some other code reconstructs/replaces the report.

### Relation pairs

`begin_relation_query` resets `pairs_checked`. This correctly models a per-relation recursion/search cap while Steps remains cumulative in the live budget instance.

### SCC iterations

`begin_scc_round` resets `scc_iterations_taken`. This correctly models one fixed-point solve rather than all inference in a callable.

### Type depth

Relation and GADT proof code compare recursive depth to `max_type_depth`.

### Diagnostic notes

A production read/charge site was not found. The field currently expresses policy without enforcement.

### Residual nodes

`QueryBudget` can charge query-backed residual-node creation. Separately, SEMA010 `StaticEvalBudget` owns guest residual construction. The same `BudgetKind::ResidualNodes` vocabulary is used by both domains.

## 4. Why the observed `used: 10000` is misleading

`checker/body.rs` sees concrete `BudgetReport` values at direct top-level charge sites.

But `CallableAnalysisStatus` contains only:

~~~text
BudgetExceeded
~~~

with no report.

Then `db/query.rs` maps that marker to:

~~~rust
BudgetReport::new(BudgetKind::Steps, budget.max_steps, budget.max_steps)
~~~

The user-facing/replay report therefore says `used == limit`, even though `QueryBudget::charge_step` itself does not fail at equality.

This is a provenance bug. It prevents precise diagnosis and can also misreport a non-Steps dimension if a nested terminal is eventually represented only by the callable marker.

## 5. Terminal propagation is incomplete above expressions

Expression-level `AnalysisStatus` correctly distinguishes:

- Blocked;
- Cancelled;
- BudgetExceeded(BudgetReport);
- InternalFailure.

`CheckingContext::record_terminal_status` can retain these statuses.

However, body/finalization logic does not define one complete expression-to-callable terminal mapping:

- several body checks look only for `InternalFailure`;
- `CallableAnalysisStatus::BudgetExceeded` has no report;
- `finalize_with_normal_returns` converts unsettled sequence publication to `Blocked` unless the terminal is `InternalFailure`;
- the DB reconstructs budget detail.

This means “resource terminal survives at expression level” is not equivalent to “resource terminal reaches the query driver unchanged.”

opt.semantic.preserve-resource-outcomes-and-budget-provenance must introduce one deterministic terminal precedence/mapping and an operational report sidecar.

## 6. Shared checker control and its boundary

`CheckerControl` is strong inside the checker:

~~~text
Rc<RefCell<QueryBudget>>
CancellationToken
~~~

`run_flow_probe` explicitly clones that control, so ordinary speculative work shares usage and cancellation.

This is a sound starting point.

The problem is that `QueryBudget` itself is `Copy`, DB/provider APIs pass it by value, and several helpers construct defaults. Current architecture therefore lacks a type-level distinction between:

- copying configuration;
- forking a local query scope;
- sharing hard resource authority;
- starting a genuinely independent root operation.

opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes defines that distinction.

## 7. Fixed-point replay amplification

`checker/loop_analysis.rs`:

- permits eight normal loop fixed-point iterations;
- executes a probe callback per round;
- can execute an extra probe after exhaustion before weakening;
- callers run a final real pass.

For ordinary `while`, the probe callback re-analyzes the condition and body.

For `for`, the probe callback re-analyzes pattern binding/coverage and body transfer.

For nested loops, the inner loop solver is entered during each enclosing probe. The theoretical replay factor can multiply with nesting, although the actual scanner pass count is not yet measured.

This is the primary architectural explanation for why helper extraction can have a large effect.

## 8. Existing CFG: useful, but not enough

`FlowGraph::from_statements` already constructs:

- loop headers;
- backedges;
- branch conditions;
- joins;
- break/continue/return/throw edges.

`reachable_nodes` already uses a graph worklist.

But the checker does not execute semantic transfer from this graph. `FlowNode` has no direct source-transfer payload beyond `Statement(usize)`/range/kind, and nested expression nodes do not expose a complete reusable transfer object.

opt.semantic.cfg-worklist-loop-fixed-point-analysis should add an attachment/transfer layer to the existing graph rather than building a parallel CFG.

## 9. Flow-state work violates the current resource story in two ways

### 9.1 Structural work is largely outside Steps

`join_with_hierarchy`, `widen_loop_state_with_hierarchy` and `fixpoint_key` perform map/set/vector traversal and cloning without parent step charges.

A callable with a large live state can consume CPU/memory while its `Steps` counter understates that work.

### 9.2 Contract reconciliation escapes parent control

Flow join/widen calls:

~~~text
reconcile_binding_contract
  -> check_knowledge_against_type
     -> QueryBudget::default()
     -> CancellationToken::new()
~~~

The relation itself is “budgeted,” but against a newly minted pool unrelated to the parent query.

This is worse than simple under-metering: cancellation and hard authority are inconsistent inside one loop solve.

## 10. Boolean relation wrappers can manufacture semantic failure

`types::relation::is_subtype` returns:

~~~text
check_subtype_bounded(...).is_proven()
~~~

using its own default control.

Thus these outcomes all become `false`:

- genuine Refuted;
- Blocked;
- Cancelled;
- BudgetExceeded;
- InternalFailure.

Verified consequences in current production source include:

- flow refinement skipped or altered;
- trait generic constraint reported unsatisfied;
- impl applicability treated as absent;
- enum requirement reported incompatible;
- associated GADT owner reported conflicting;
- sequence spread reported incompatible.

This violates the established semantic epistemic rule that inability to prove is not proof of falsehood.

opt.semantic.bounded-authoritative-relation-calls is a P0 correctness ticket independent of performance tuning.

## 11. Row convenience API has the same class of defect

`RecordRowSolver<TypeId>::unify` has a controlled internal solver but wraps it with fresh control and maps both cancellation and budget exhaustion to `RecordRowFailure::KindMismatch`.

This must be corrected in opt.semantic.preserve-resource-outcomes-and-budget-provenance. opt.semantic.row-solver-transaction-journal/opt.semantic.row-normalization-and-lacks-index/opt.semantic.row-unification-streaming-diff still own the separate performance work of replacing whole-solver clones, optimizing row normalization/lacks handling, and reducing proportional row-shape temporaries.

## 12. Finite static iteration currently multiplies allowance

The finite-exact `for` branch calls:

~~~text
grant_steps(exact_items.len() * 128)
~~~

inside the `evaluate_step` closure.

The closure is invoked by the loop solver and the final pass, so one source site's allowance can be added repeatedly.

This undermines any attempt to interpret `max_steps` as a stable hard ceiling and means convergence behavior changes available capacity.

opt.semantic.finite-grants-and-static-budget-boundary requires one idempotent grant per semantic static-iteration instance and a separate non-increasable hard ledger.

## 13. Static evaluation is a separate resource domain

SEMA010 introduced a strong guest execution model:

- `StaticEvalBudget`;
- fuel;
- semantic bytes;
- call depth;
- residual accounting;
- cache-independent execution budget semantics.

`StaticEvaluator` uses `self.static_budget` for residual interning and guest operations.

It also retains an ambient `QueryBudget` for semantic/type operations performed during evaluation/specialization.

That two-budget shape is intentional. SBUD must improve query authority without moving guest work back into QueryBudget.

## 14. Observability gap

Existing counters are useful but incomplete for this incident.

Already available:

- relation checks/steps;
- inference sessions/constraints;
- query budget exhaustion;
- query lifecycle/incremental counters.

Missing for root-cause attribution:

- semantic work kind per actual charge;
- loop solver/probe counts;
- work per probe versus final pass;
- finite grant events;
- flow join/widen/fixpoint element visits;
- hard authority/query scope usage;
- top charged source regions.

opt.semantic.work-attribution-and-budget-diagnostics extends existing telemetry rather than creating a second framework.

## 15. Target architecture

The target is summarized in `architecture/resource-model.md`:

~~~text
copyable resource policy
        |
explicit root resource authority + cancellation
        |
explicit query scope / local allowance
        |
algorithm-local scopes
        |
structured work charge + attribution
~~~

The key semantic property is:

> splitting or nesting the same logical work may change local scheduling/fairness, but cannot silently mint new hard resource authority.

## 16. Recommended implementation sequence

### Phase A — correctness and authority

- opt.semantic.preserve-resource-outcomes-and-budget-provenance terminal/report preservation;
- opt.semantic.bounded-authoritative-relation-calls bounded authoritative relations;
- opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes explicit resource scope;
- opt.semantic.finite-grants-and-static-budget-boundary idempotent finite grants.

### Phase B — observability

- opt.semantic.work-attribution-and-budget-diagnostics work attribution;
- opt.runtime.allocation-and-memory-observability budget-relevant structural/allocation counters.

Run the unsplit scanner and establish an actual work breakdown.

### Phase C — loop architecture

- opt.semantic.cfg-worklist-loop-fixed-point-analysis executable CFG/worklist stabilization;
- opt.semantic.probe-local-semantic-reuse exact probe-local reuse using existing SCO mechanisms.

### Phase D — specialized hot work

- opt.semantic.inference-relation-projection-proof-work solver/proof resource integration;
- opt.semantic.coverage-gadt-row-budget-scaling coverage/GADT scaling;
- opt.semantic.flow-state-work-and-memory-accounting flow-state work/memory.

### Phase E — policy cleanup and qualification

- opt.semantic.budget-dimension-ownership-and-enforcement dimension cleanup;
- opt.semantic.scaling-regression-and-qualification scaling/cold-warm qualification;
- only then reconsider defaults.

## 17. Decision summary

| Question | Ruling |
|---|---|
| Is the 10k incident only an undersized constant? | No |
| Is loop fixed-point replay a proven amplifier? | Yes |
| Is exact dominant scanner work known? | No; instrument first |
| Does helper extraction change resource geometry? | Yes |
| Are all semantic operations currently under one hard ledger? | No |
| Are there fresh-budget relation escapes? | Yes |
| Can resource exhaustion become semantic falsehood in current convenience paths? | Yes |
| Is `used:10000` the exact failing charge? | No |
| Is current FlowGraph already the executable solver? | No |
| Does finite static iteration grant once per semantic site? | No; current placement can repeat grants |
| Should StaticEvalBudget be merged into QueryBudget? | No |
| Should 10k be raised now? | No |
