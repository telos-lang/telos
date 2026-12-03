# Semantic budget architecture audit

Audit base: **feat/const-data @ 101106a3cfcef7a262f364a8bb674a501611ae40**  
Purpose: source-backed architecture analysis for SBUD tickets.

## 1. Incident interpretation

The CLI scanner failure is not evidence that 10,000 is simply too small. It demonstrates that the current accounting unit and the current fixed-point execution unit are poorly aligned.

The pre-split scanner contains an outer argument loop, a grouped-short-option loop in one branch, a rest-positional loop in another branch, several Option/Result/enum matches, mutable flow state, collection access and ordinary method calls. The loop solver re-runs source-level semantic analysis while finding a stable loop header. Consequently, semantic work inside the loop can be repeated even when most of the work is invariant between passes.

Extracting helper functions changes query geometry: each helper becomes a new callable analysis with a new budget, and the outer loop now pays for a call-site analysis rather than rechecking the helper body. That is a useful mitigation but not an acceptable language/compiler requirement.

## 2. Budget structure

**telos-semantic/src/types/outcome.rs:70-81** defines QueryBudget. Default policy includes a 10,000 max_steps allowance plus independent relation-pair, SCC-iteration, type-depth, diagnostic-note and residual-node bounds.

**outcome.rs:143-150** charges one aggregate step.  
**outcome.rs:159-162** can increase max_steps.  
**outcome.rs:171-188** resets and charges relation pairs per relation query.  
**outcome.rs:196-213** resets and charges SCC iterations per fixed point.

This means the dimensions have intentionally different scopes. The historical failure mode where relation/SCC local caps accidentally behaved like whole-callable caps has already been addressed by reset APIs. The remaining Steps counter is deliberately aggregate.

## 3. Shared checker authority versus copied query budgets

**checker/context.rs:121-145** creates CheckerControl with an Rc<RefCell<QueryBudget>>. Calls, relations, coverage and inference invoked through a CheckingContext therefore share a single mutable step ledger.

However, QueryBudget itself is Copy. At DB boundaries, a budget can be passed by value into another provider without debiting the caller's instance. **db/query.rs:6346-6353** passes Some(budget) into formal dependency revalidation while the callable body later receives its own copied value. Elsewhere, internal semantic helpers create QueryBudget::default() and fresh CancellationToken values.

This is not automatically wrong: independent DB queries may legitimately have independent local allowances. But the repository lacks one explicit contract describing which boundaries mint resource authority and which must borrow a parent authority. Without that contract, helper extraction, provider decomposition or convenience APIs can change resource behavior even when semantic work is equivalent.

## 4. Loop fixed-point amplification

**checker/loop_analysis.rs:6** sets MAX_LOOP_FIXPOINT_ITERATIONS to 8. The solver repeatedly calls the probe callback, joins reachable backedges and widens the loop header. If the limit is exhausted it runs another probe before weakening unstable facts.

Ordinary while analysis in **checker/expression.rs::synthesize_while_expr** evaluates the condition, splits flow, analyzes the body and records backedges inside the probe callback. After the solver returns, it performs a final real evaluation at the stable header.

Therefore one source loop can analyze its condition/body multiple times. A nested loop is analyzed from within each enclosing probe, which can multiply work. The exact multiplier for scanner.scan is not established because current telemetry does not record per-loop probe counts or semantic work per probe.

## 5. Probe isolation and why it still costs

**checker/context.rs::run_flow_probe** creates a child CheckingContext so speculative diagnostics/products do not become final authority, while sharing the TypeStore monotonically and cloning the same CheckerControl. This is a sound publication design and should be preserved.

The optimization target is not to give probes free budgets. The target is to make probes execute only the semantic work needed to recompute changed abstract-flow facts.

## 6. Expensive shared-step producers

The following paths charge the same semantic step ledger when invoked through the checker:

- **types/relation.rs** — recursive type relation expansion, plus RelationPairs.
- **checker/inference.rs** — constraint/variable/edge traversal, plus SCC iterations.
- **types/projection.rs** — projection normalization.
- **generic_evidence.rs** — generic refinement/proof work.
- **checker/coverage/usefulness.rs** — usefulness search states.
- **checker/coverage/inhabitation.rs** — constructor/inhabitation traversal.
- **checker/gadt_proof.rs** — local proof recursion.
- **types/row_solver.rs** — row shape solving when a caller passes the shared budget.
- static residual/specialization code where QueryBudget represents semantic/type work rather than StaticEvalBudget guest fuel.

The repository already has useful counters such as TypeRelationSteps and GenericInferenceConstraintsVisited, but it cannot currently reconstruct a complete per-callable budget ledger.

## 7. Correctness defects in resource outcome handling

The strongest concrete defect found during this audit is **types/row_solver.rs:451-468**. RecordRowSolver<TypeId>::unify creates a new default QueryBudget and CancellationToken, calls the controlled solver, and then maps both ControlFailure::Cancelled and ControlFailure::Budget(_) to RecordRowFailure::KindMismatch.

Operational failure must never become a proof of semantic mismatch. Even if the wrapper is currently narrow, its result type permits downstream code to treat resource exhaustion as a source-type error.

A second provenance loss occurs at **db/query.rs:6680+**. CallableAnalysisStatus has only a BudgetExceeded marker, so the DB reconstructs a generic Steps(max_steps,max_steps) report. The original BudgetReport and the operation that produced it are unavailable.

## 8. Fresh-budget islands

Current branch source contains production fresh-budget/cancellation creation at, among others:

- **checker/context.rs:3379-3380** — static semantic evaluation helper path.
- **impls.rs:1071, 1171, 1199, 1282, 1710, 1914, 2002, 2720, 3238, 3268, 5956, 6337** — projection normalization, witness compatibility and conformance construction paths.
- **types/relation.rs** public convenience APIs — standalone relation helpers.
- **types/row_solver.rs:453-454** — convenience unify.
- **types/annotation.rs** internal static/type-formation evaluation paths.
- **snapshot.rs:898-899** — snapshot-level standalone projection normalization.
- top-level compiler/session entry points that correctly create the root budget.

Each site must be classified. Top-level service APIs may legitimately mint a root policy. Transitive checker/conformance work should generally inherit cancellation and a parent hard authority.

## 9. Unmetered flow-state work

**checker/flow/state.rs:622+** joins reachable states by collecting binding and field IDs, building temporary vectors, joining type knowledge, reconciling contracts and cloning maps. **widen_loop_state_with_hierarchy** clones binding maps and traverses changing facts. **fixpoint_key** projects the full state for equality.

None of these functions receives CheckerControl. Thus max_steps is not a complete CPU or memory bound. Repeated large-flow-state joins can be expensive while consuming few or no semantic steps.

The plan should not blindly insert charge_step inside every map operation. First add structural counters and determine a stable cost model. A dedicated flow-fact/work dimension may be more meaningful than overloading Steps.

## 10. Finite grants

**checker/statement.rs** grants semantic steps for finite exact static iteration using a per-item constant before unrolling rows. **types/outcome.rs::grant_steps** saturating-adds to max_steps.

The concept is defensible: known finite work should not starve unrelated checks under a flat baseline allowance. The missing contract is a hard parent ceiling and attribution of granted work. A huge known extent must not be able to saturate max_steps toward u64::MAX and thereby defeat the safety policy.

## 11. Static-evaluation boundary

SEMA010 established a separate StaticEvalBudget for guest fuel, semantic bytes, residuals and call depth, plus cache-independent budget semantics. That separation is correct.

QueryBudget should continue to meter semantic/type operations performed during static analysis; StaticEvalBudget should meter guest computation. They may share cancellation and activity/purity observation, but must not be merged into one undifferentiated counter.

## 12. Recommended architecture

The target architecture has four layers:

1. **Root resource authority** — one semantic update/query policy owns the non-bypassable hard ceiling and cancellation.
2. **Scoped algorithm limits** — relation pairs, type depth, SCC rounds, coverage/GADT/row search and similar dimensions enforce local safety.
3. **Attributable work ledger** — every charged unit has a stable SemanticWorkKind and optional query/source scope.
4. **Efficient fixed-point execution** — CFG dirty-worklist propagation plus exact query-local memoization ensures unchanged semantic work is not repeatedly charged.

The hard ceiling remains even when local scopes reset. Finite work may receive a local allowance without minting new hard authority.

## 13. Main verification hypothesis

After removing repeated source-level loop analysis, normal valid functions should scale approximately with the number of affected CFG transfers and genuinely changed semantic inputs, not with the product of fixed-point pass counts for syntactically nested loops.

The unsplit scanner is the first real-program discriminator. Synthetic series then separate straight-line size, loop body size, loop nesting, match size, generic inference complexity and live-flow-state cardinality.
