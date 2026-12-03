# Status — semantic-analysis budget optimization

Date: 2026-12-03  
State: PLANNED / NOT IMPLEMENTED  
Repository branch: **feat/const-data**  
Planning audit base: **101106a3cfcef7a262f364a8bb674a501611ae40**

## Current evidence

The supplied local-worktree handoff reports:

~~~text
target/release/archon check --toolchain .   --manifest-path packages/cli/Archon.toml --offline

checked cli 0.1.0: no errors
~~~

The prior failure was:

~~~text
semantic update budget exceeded:
BudgetReport { kind: Steps, limit: 10000, used: 10000 }
~~~

and replay attribution identified **scanner.scan(_,_)**, near the positional-rest branch. The local helper extraction cleared the package check.

The GitHub branch at this planning base still contains the monolithic scanner in **packages/cli/src/scanner.telos:67-199**, including the outer loop at approximately line 75, grouped-short loop at approximately line 130, and positional-rest loop at approximately line 182. This is useful because the branch source preserves the real-world stress shape needed by SBUD-010.

## Verified source findings

- **types/outcome.rs:70-81** — QueryBudget owns max_steps, relation-pair, SCC-iteration, type-depth, diagnostic-note and residual-node dimensions.
- **types/outcome.rs:143-162** — charge_step increments the shared counter; grant_steps enlarges max_steps.
- **types/outcome.rs:164-213** — relation-pair and SCC-iteration counters have local reset semantics while max_steps remains aggregate.
- **checker/context.rs:121-145** — CheckerControl stores QueryBudget behind Rc<RefCell<_>> and shares it with checker suboperations.
- **checker/context.rs:2175+** — flow probes create isolated child checking contexts but share CheckerControl.
- **checker/loop_analysis.rs:6** — MAX_LOOP_FIXPOINT_ITERATIONS is 8.
- **checker/loop_analysis.rs:35-116** — the loop solver repeatedly invokes semantic probe callbacks, joins/widens states, and may perform an additional exhaustion probe.
- **checker/expression.rs::synthesize_while_expr** — each loop probe analyzes the condition and body again, then a final real pass runs after convergence.
- **checker/statement.rs::Statement::For** — runtime/static for analysis also uses the loop fixed-point engine; finite exact static iteration grants additional semantic steps.
- **checker/coverage/usefulness.rs** and **coverage/inhabitation.rs** — coverage search charges shared semantic steps.
- **checker/inference.rs** — generic inference charges shared steps while revisiting constraints and has a separate SCC-iteration cap.
- **types/relation.rs** — recursive relation work charges both Steps and per-relation RelationPairs.
- **types/row_solver.rs:451-468** — the convenience unify API creates a fresh default budget/cancellation token and collapses budget/cancel failure to KindMismatch.
- **checker/context.rs:3379-3380** and multiple **impls.rs** sites — production semantic code creates fresh default query budgets/cancellation tokens at internal boundaries.
- **db/query.rs:6346-6353** — formal dependency preflight receives a copied QueryBudget value.
- **db/query.rs:6680+** — CallableAnalysisStatus::BudgetExceeded is converted to a reconstructed Steps(max,max) report.
- **checker/flow/state.rs:622+** — joins/widening scan and clone bindings/fields/proofs without charging QueryBudget steps.

## Open questions to answer with instrumentation

1. What fraction of the original scanner's steps are inference, relation, projection/proof, coverage, flow transfer, or other work?
2. How many outer and nested loop probe passes occur for scanner.scan?
3. How much semantic work is unchanged between consecutive loop probes?
4. How much unmetered flow-state work accompanies one charged semantic step?
5. Which production fresh-budget sites are intentional query roots and which are authority escapes?
6. Does any budget/cancellation outcome besides RecordRowSolver::unify collapse into semantic rejection or generic blocking?
7. What normal large-function envelope is achievable after repeated-work removal without increasing the hard safety ceiling?

## Exit criteria

This plan closes only when:

- the unsplit scanner-shaped regression compiles under normal policy;
- controlled large-function scaling is acceptable and non-exponential in loop nesting;
- every budget/cancellation outcome remains operationally distinct from semantic mismatch;
- budget reports preserve origin and work attribution;
- child semantic work cannot silently mint fresh resource authority;
- flow-state CPU/memory work is measured and bounded;
- finite grants cannot erase the hard parent resource limit;
- cold, retained-session and replayed semantic analyses agree on authoritative results.
