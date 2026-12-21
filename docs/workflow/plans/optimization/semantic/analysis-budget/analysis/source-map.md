# Verified source map — semantic resource and budget architecture

Production source is unchanged across the SBUD audit/revalidation interval. These anchors are symbol-first; line numbers are intentionally secondary because documentation commits do not freeze future source positions.

## Core resource types

### `telos-semantic/src/types/outcome.rs`

- `BudgetKind`
- `BudgetReport`
- `QueryBudget`
- `QueryBudget::charge_step`
- `QueryBudget::grant_steps`
- `QueryBudget::begin_relation_query`
- `QueryBudget::charge_pair`
- `QueryBudget::begin_scc_round`
- `QueryBudget::charge_scc_iteration`
- `QueryBudget::charge_residual_node`
- `CancellationToken`

Key facts: QueryBudget is Copy; Steps fail after exceeding max; DiagnosticNotes limit has no verified charge site.

## Checker control

### `telos-semantic/src/checker/context.rs`

- `CheckerControl`
- `CheckerControl::relation`
- `CheckingContext::run_flow_probe`
- `CheckingContext::check_subtype_with_generic_evidence`
- `CheckingContext::check_knowledge_against_type`
- `CheckingContext::record_terminal_status`
- `CheckingContext::finalize_with_normal_returns`
- `CheckingContext::join_flow_states`

Key facts: flow probes share CheckerControl; bounded context relation paths exist and should replace unbounded helpers; finalization does not preserve all operational terminal classes exactly.

## Callable body/query boundary

### `telos-semantic/src/checker/body.rs`

- `CallableBodyRequest`
- `ObservedCallableAnalysis`
- `analyze_callable_body_with_attribute_context`
- direct top-level `ctx.charge_step()` stops

### `telos-semantic/src/checker/analysis.rs`

- `AnalysisStatus`
- `CallableAnalysisStatus`

### `telos-semantic/src/db/query.rs`

- `query_callable_body_with_requirement`
- formal semantic dependency preflight
- callable body request creation
- terminal query publication

Key facts: exact BudgetReport is dropped before DB terminal; DB reconstructs Steps(max,max); QueryBudget copies cross provider/body setup.

## Loop/flow architecture

### `telos-semantic/src/checker/loop_analysis.rs`

- `MAX_LOOP_FIXPOINT_ITERATIONS`
- `solve_loop_header`
- `solve_loop_header_with_limit`

### `telos-semantic/src/checker/expression.rs`

- `synthesize_while_expr`
- while-let/structured loop paths

### `telos-semantic/src/checker/statement.rs`

- `Statement::For` analysis
- `STATIC_ITERATION_STEPS_PER_ITEM`
- finite exact iteration `grant_steps`

### `telos-semantic/src/checker/flow/graph.rs`

- `FlowGraph`
- `FlowNodeKind`
- `FlowEdgeKind`
- `FlowGraph::reachable_nodes`
- `FlowGraph::from_statements`

### `telos-semantic/src/checker/flow/state.rs`

- `FlowState::join_with_hierarchy`
- `FlowState::widen_loop_state_with_hierarchy`
- `FlowState::fixpoint_key`

Key facts: fixed point re-runs source analysis; CFG is topology not executable transfer; flow structural work is outside parent Steps.

## Relation authority

### `telos-semantic/src/types/relation.rs`

- `is_subtype` — unbounded/lossy bool wrapper
- `check_subtype_bounded`
- `check_knowledge_against_type` — unbounded convenience
- `check_knowledge_against_type_bounded`
- `check_assignability` / bounded counterpart

### `telos-semantic/src/checker/binding.rs`

- `reconcile_binding_contract`

### Verified production boolean/unbounded consumers

- `checker/flow/transfer.rs`
- `traits.rs`
- `impls.rs`
- `enum_requirements.rs`
- `checker/context.rs::local_type_is_soundly_widenable`
- `checker/associated.rs`
- `checker/sequence_literal.rs`

Key fact: non-proven operational relation outcomes can currently be observed as false or detached from parent control.

## Inference/proof/search

### `telos-semantic/src/checker/inference.rs`

- constraint propagation/fixed point
- shared CheckerControl step/SCC charging

### `telos-semantic/src/types/projection.rs`

- bounded projection normalization contexts

### `telos-semantic/src/generic_evidence.rs`

- `ConformanceProofContext`
- proof/refinement work

### `telos-semantic/src/checker/coverage/usefulness.rs`

- `CoverageEngine`
- usefulness search charging

### `telos-semantic/src/checker/coverage/inhabitation.rs`

- inhabitation work charging

### `telos-semantic/src/checker/gadt_proof.rs`

- local proof control/depth

### `telos-semantic/src/types/row_solver.rs`

- `RecordRowSolver<TypeId>::unify`
- controlled row shape solving

Key fact: row convenience API collapses budget/cancellation; algorithm optimization remains SCO-owned.

## Static evaluation boundary

### `telos-semantic/src/static_eval/budget.rs`

- `StaticEvalBudget`
- static fuel/bytes/depth/residual limits

### `telos-semantic/src/static_eval/residual.rs`

- `ResidualBudget`
- QueryBudget adapter
- StaticEvalBudget adapter

### `telos-semantic/src/static_eval/machine.rs`

- `StaticEvaluator`
- ambient QueryBudget semantic operations
- `static_budget` guest operations
- residual interning through static_budget
- shared-root nested evaluation

### `telos-semantic/src/structural_reflection.rs`

- `StructuralReflectionProjector::with_budget`
- optional StaticEvalBudget/cancellation

## Real-program regression

### `packages/cli/src/scanner.telos`

- `scan`
- outer `while index < args.size`
- grouped-short `while offset < body.byteCount`
- `PositionalMode::Rest` inner `while index < args.size`

Branch fixture remains monolithic at revalidation snapshot.

## Existing policy authority

### `docs/implementation/SEMA002-semantic-authority-and-identity/C1-formal-epistemic-foundation/P1-semantic-authority-bugfixes.md`

Already states:

- production checker transfer must use caller's real bounded relation control;
- unbounded wrappers may remain convenience APIs;
- “not proven” must not be treated as proved/refuted by lossy conversion.

### `docs/implementation/SEMA010-static-evaluation-budget/`

Owns guest static resource semantics. SBUD must preserve rather than replace it.

## Sibling optimization ownership

### `docs/workflow/plans/optimization/compiler/semantic-compilation/`

Current concrete implementation owners:

- opt.semantic.inference-worklist-solver — inference worklist;
- opt.semantic.relation-context-memoization/004 — relation memo/traversal;
- opt.semantic.row-solver-transaction-journal/006/018 — row transaction/normalization/streaming diff;
- opt.semantic.substitution-and-projection-rewrite-memoization — substitution/projection;
- opt.runtime.allocation-and-memory-observability — broad counters;
- opt.semantic.inference-provenance-local-merge — inference provenance-local merge.

SBUD remains the resource-contract owner across these changes.
