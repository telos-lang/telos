# SBUD-002 — Define budget ownership scopes and eliminate fresh-budget escapes

Priority: **P0 architecture**  
State: OPEN  
Depends on: SBUD-001  
Coordinates: SBUD-009, OPT-005, OPT-006

## Problem

The repository currently has two resource-sharing models:

- CheckerControl stores QueryBudget behind Rc<RefCell<_>>, so nested checker work shares one aggregate Steps ledger.
- QueryBudget itself is Copy, and numerous APIs create or receive independent QueryBudget values.

Without an explicit ownership contract, refactoring across helper/query boundaries can change resource behavior.

Concrete examples:

- **checker/context.rs:121-145** — shared checker control.
- **db/query.rs:6346-6353** — formal dependency revalidation receives Some(budget) by value; the callable body later receives its own value.
- **checker/context.rs:3379-3380** — an internal static semantic evaluation path creates a fresh default QueryBudget and CancellationToken.
- **impls.rs** creates fresh defaults at multiple production normalization/witness/conformance sites, including approximately lines 1071, 1171, 1199, 1282, 1710, 1914, 2002, 2720, 3238, 3268, 5956 and 6337.
- **types/row_solver.rs:453-454** — convenience row unification creates a fresh budget/cancel token.
- **types/relation.rs** public convenience helpers create standalone default budgets.
- **snapshot.rs:898-899** — snapshot-level projection normalization creates a standalone root budget, which may be a legitimate service boundary.

The architecture must distinguish legitimate query roots from transitive work that is not allowed to mint new hard resource authority.

## Required model

Introduce a documented three-level contract.

### A. Root hard authority

A semantic update or independently callable public semantic service owns:

- hard total semantic work ceiling,
- cancellation token,
- optional memory/work ceilings,
- immutable policy configuration.

Creating this authority is explicit and rare.

### B. Query/callable allowance

A callable/query may have a baseline local allowance used for fairness and diagnostics. This allowance may reset when beginning a genuinely independent query, but it cannot exceed or replace the root hard authority.

### C. Algorithm-local limits

Relation pairs, type depth, SCC iterations, residual nodes, coverage/GADT/row search and similar caps remain local. Resetting them does not reset the parent hard work ledger.

## Implementation direction

Prefer a resource-control type that makes ownership explicit rather than relying on QueryBudget::Copy semantics. Possible shape:

~~~text
SemanticResourceAuthority
  hard ledger + cancellation
    |
    +-- SemanticQueryControl
          local counters / attribution
          |
          +-- relation scope
          +-- inference fixed point
          +-- coverage search
~~~

Do not commit to names before implementation, but enforce the ownership distinction in types.

### Fresh-budget audit

Classify every production QueryBudget::default/new site as:

1. root service boundary — allowed, documented;
2. algorithm test fixture — allowed;
3. transitive semantic work — must inherit parent authority;
4. compatibility API — must be renamed/documented so checker code cannot accidentally call it.

Fresh CancellationToken::new inside transitive work is equally suspect because it can make cancellation non-propagating.

### DB provider boundaries

Define whether a dependency provider is an independent query scope or child work under the caller's root authority. Independent local allowance is acceptable; independent hard authority is not.

Retained/incremental replay must not get more total hard authority merely because work was decomposed into more provider invocations.

## Files

Primary:

- **telos-semantic/src/types/outcome.rs**
- **telos-semantic/src/checker/context.rs**
- **telos-semantic/src/db/query.rs**
- **telos-semantic/src/session.rs**
- **telos-semantic/src/impls.rs**
- **telos-semantic/src/types/relation.rs**
- **telos-semantic/src/types/row_solver.rs**
- **telos-semantic/src/types/annotation.rs**
- **telos-semantic/src/snapshot.rs**

Coordinate static guest execution with **telos-semantic/src/static_eval/budget.rs** but do not absorb StaticEvalBudget into this authority.

## Tests

- Nested checker relation/inference/coverage work exhausts the same hard parent ceiling.
- Splitting equivalent semantic work across helper/provider boundaries does not multiply the hard ceiling.
- Independent public snapshot query receives a new documented root authority.
- Cancellation of the parent interrupts conformance/projection/row/static-semantic child work.
- Relation-pair and SCC counters reset locally while hard work remains monotonic.
- Incremental replay and cold analysis observe equivalent hard-authority semantics for the same work plan.

## Acceptance

- Every production fresh QueryBudget/CancellationToken site has an explicit boundary classification.
- Transitive semantic work cannot create an uncontrolled default budget.
- The root hard ledger is non-bypassable by helper extraction, provider decomposition or nested loops.
- Existing local algorithm limits retain their intended reset semantics.
