# Budget and cancellation call-site inventory

Verification snapshot: `feat/const-data@d505ef4f44935d0c05d6db693bd9029f4f41431a`  
Method: branch-specific GitHub source reads plus repository search, followed by direct source verification for the correctness-sensitive call sites below.

This document distinguishes **verified authority roots**, **verified shared-control paths**, **verified escapes**, and **sites still requiring classification**. A search hit alone is not treated as proof that a path is production-reachable.

## 1. Root/shared-control paths

### Compiler semantic update root

`telos-core/src/modules/compile.rs` invokes the semantic session with `QueryBudget::default()` and a new cancellation token. This is a legitimate root-policy creation candidate.

The architectural question is not “ban every default budget”; it is “only explicit root/service boundaries may mint hard authority.”

### Callable body

`telos-semantic/src/checker/body.rs::CallableBodyRequest` accepts a budget/token and constructs one `CheckerControl`.

`CheckerControl` then shares the live budget through `Rc<RefCell<_>>`.

### Flow probes

`CheckingContext::run_flow_probe` constructs an isolated child checking context with `self.control.clone()`. This correctly shares ordinary budget/cancellation while discarding most speculative products.

### Bounded checker relations

`CheckingContext::check_knowledge_against_type` calls `CheckerControl::relation` and `check_knowledge_against_type_bounded`. This is the model authoritative checker code should follow.

## 2. DB/provider copied-budget boundaries

`db/query.rs::query_callable_body_with_requirement` receives `budget: QueryBudget` by value.

Before body analysis it invokes formal dependency readiness with `Some(budget)`; later it passes `budget` into `CallableBodyRequest`. Because `QueryBudget` is `Copy`, these are independent mutable usage values.

This may be intentional local-query fairness, but it is not a non-bypassable hard resource model. opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes must replace implicit copy semantics with explicit scope forking that shares the hard ledger.

## 3. Verified unbounded relation wrappers

### `types::relation::is_subtype`

Current implementation:

~~~rust
pub fn is_subtype(...) -> bool {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    check_subtype_bounded(..., &mut budget, &cancellation).is_proven()
}
~~~

Consequences:

- creates fresh resource authority;
- ignores parent cancellation;
- converts every non-proven terminal state to `false`.

Verified production uses include:

| File | Semantic decision affected |
|---|---|
| `checker/flow/transfer.rs` | positive/negative type refinements and contradictions |
| `traits.rs` | generic constraint/equivalence formation |
| `impls.rs` | constraint implication/applicability |
| `enum_requirements.rs` | case return compatibility |
| `checker/context.rs::local_type_is_soundly_widenable` | local proof/widening |
| `checker/associated.rs` | GADT owner compatibility |
| `checker/sequence_literal.rs` | expected spread element compatibility |

Repository search also finds uses in static membership/fits paths; classify those consumers before migration to select the correct structured outcome type.

### `types::relation::check_knowledge_against_type`

This is explicitly documented in source as an “Unbounded convenience wrapper.” It creates a fresh default budget/token.

A verified production path is:

~~~text
FlowState::join_with_hierarchy / widen_loop_state_with_hierarchy
  -> reconcile_binding_contract
  -> check_knowledge_against_type
  -> fresh QueryBudget + fresh CancellationToken
~~~

That means the current loop fixed point does not have one coherent cancellation/resource authority even though its probe context shares CheckerControl.

### `check_assignability`

The unbounded wrapper similarly creates fresh control. Current source search shows a production static-value-store consumer. Classify its semantic authority before changing API.

## 4. Verified terminal collapse

### Row unification

`types/row_solver.rs::RecordRowSolver<TypeId>::unify` creates fresh control and maps:

~~~text
ControlFailure::Cancelled
ControlFailure::Budget(_)
  -> RecordRowFailure::KindMismatch
~~~

This is an operational-to-semantic collapse and must be removed.

### Callable terminal/report propagation

Expression `AnalysisStatus` can carry `BudgetExceeded(BudgetReport)`. `CheckingContext::record_terminal_status` retains non-ready status.

But:

- `CallableAnalysisStatus::BudgetExceeded` carries no report;
- body control checks explicitly promote only `InternalFailure` from `terminal_status` at several points;
- `finalize_with_normal_returns` maps unsettled publication with a non-internal terminal to `Blocked`;
- the DB reconstructs a generic Steps report.

The implementation must establish one terminal-precedence function and preserve exact operational cause in a sidecar through the query boundary.

## 5. Verified fresh-budget production sites requiring classification

The following are not all defects; they are audit anchors that need root-vs-child classification.

### `impls.rs`

Fresh `QueryBudget::default()` / cancellation appear in projection normalization, witness compatibility and conformance construction paths at several sites. These are high-risk because they may execute transitively during semantic update.

Classify each site as:

- independent semantic service/root;
- child of an existing query/control;
- post-publication pure convenience.

Child work must inherit root hard authority/cancellation.

### `checker/context.rs`

An internal static semantic evaluation path around the static body/product evaluation code creates fresh query control. Determine whether it is logically a nested semantic query and wire parent authority if so.

### `types/annotation.rs`

Static/type-formation evaluation creates fresh query control in some paths. Classify by caller authority.

### `snapshot.rs::normalize_projection_type`

Creates a fresh budget/token from an immutable snapshot. This looks like a legitimate standalone public service boundary, but the API should document that it begins a new root operation.

### `types/row_solver.rs::unify`

Verified child/convenience escape; authoritative semantic paths must use controlled row APIs.

### `generic_evidence::ConformanceProofContext::new`

Initializes a default budget/token. Callers that use it inside an existing semantic query must override/inherit control rather than silently starting a root.

## 6. Fixed-point and finite-grant sites

### Loop fixed point

`checker/loop_analysis.rs` has eight normal iterations, an optional additional exhaustion probe and a caller-owned final real pass.

All probes share CheckerControl, except work that escapes through unbounded helpers as described above.

### Static finite iteration

`checker/statement.rs` defines `STATIC_ITERATION_STEPS_PER_ITEM = 128`.

The grant is currently executed inside `evaluate_step`, which is invoked by probes and final execution. Thus grant amount depends on convergence/replay count.

This should be corrected before interpreting `max_steps` as a meaningful limit.

## 7. QueryBudget dimension inventory

| Dimension | Current owner/use | Reset/scope today | Audit result |
|---|---|---|---|
| `Steps` | QueryBudget | cumulative within one live copied/shared value | enforced, but authority can fork implicitly |
| `RelationPairs` | QueryBudget relation checker | reset by `begin_relation_query` | enforced |
| `SccIterations` | QueryBudget inference/SCC | reset by `begin_scc_round` | enforced |
| `TypeDepth` | relation/GADT recursion | depth argument per recursive search | enforced |
| `DiagnosticNotes` | QueryBudget field / BudgetKind | no production read found | **configured but inert** |
| `ResidualNodes` | QueryBudget residual adapter; also StaticEvalBudget guest residuals | domain-dependent | enforced in both authorities; ownership must be documented |
| `StaticFuel` | StaticEvalBudget | static evaluation root | not QueryBudget-owned |
| `StaticSemanticBytes` | StaticEvalBudget | static evaluation root | not QueryBudget-owned |
| `StaticCallDepth` | StaticEvalBudget | static evaluation root | not QueryBudget-owned |

`BudgetKind` is a shared reporting vocabulary; the presence of a variant does not imply `QueryBudget` owns that dimension.

## 8. Static residual boundary

`static_eval/residual.rs` defines one `ResidualBudget` abstraction implemented for both:

- `QueryBudget`: query-backed payload work + residual node creation;
- `StaticEvalBudget`: guest fuel/semantic bytes/residual-node accounting.

`StaticEvaluator` itself passes `self.static_budget` to residual construction. This is consistent with SEMA010.

Do not “fix” the dual implementation by merging budgets. Instead audit whether query-backed residual interning is still production-required and document each authority domain.

## 9. Required repository guards

After opt.semantic.bounded-authoritative-relation-calls/opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes migration, CI or focused tests should make the following repository searches intentionally boring:

~~~text
authoritative checker/flow/conformance modules:
  no calls to relation::is_subtype(...)
  no calls to unbounded check_knowledge_against_type(...)
  no fresh QueryBudget::default() in transitive semantic work
  no fresh CancellationToken::new() in transitive semantic work
~~~

Exceptions should be small, documented root/service APIs or tests.
