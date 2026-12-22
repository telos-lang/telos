---
ticket_code: T0082
---

# opt.semantic.probe-local-semantic-reuse — Reuse exact flow-invariant semantic work across fixed-point probes

Priority: **P1**  
State: **PARTIAL / exact relation and helper reuse implemented; broader probe reuse pending**\
Depends on: opt.semantic.work-attribution-and-budget-diagnostics  
Coordinates: opt.semantic.cfg-worklist-loop-fixed-point-analysis; consumes opt.semantic.relation-context-memoization/opt.semantic.substitution-and-projection-rewrite-memoization and opt.compile.inference-and-proof-work mechanisms

## Current source reconciliation — 2026-12-06

The unsafe whole-region cache remains disabled. Rank 12 added exact-authority relation memoization with dependency replay; Rank 14 added exact substitution and conformance helper caches with dependency replay. Both focused suites passed. This is a sound partial implementation, not full opt.semantic.probe-local-semantic-reuse closure: call/inference, coverage and transfer reuse, the wider changing-input matrix, and scanner-level work-saved qualification remain outstanding. See [Rank 12](../../logs/planning/optimization/program/evidence/post-weave/rank-12-opt.semantic.definitive-relation-scope.md), [Rank 14](../../logs/planning/optimization/program/evidence/post-weave/rank-14-opt.semantic.probe-local-exact-reuse.md), [opt.semantic.definitive-relation-scope](../closed/opt.semantic.definitive-relation-scope.md), and [opt.semantic.probe-local-exact-reuse](../closed/opt.semantic.probe-local-exact-reuse.md).

## Objective

Avoid redoing expensive semantic subproblems when a loop probe sees the same semantic inputs as a previous probe.

This ticket does **not** authorize a new global memo system. It defines how loop stabilization consumes existing/planned query-local reuse mechanisms without violating flow sensitivity or resource semantics.

## Why whole-expression caching is unsound

The same source expression can have different semantic inputs across flow states:

- receiver refinement;
- argument refinement;
- initialization knowledge;
- mutable binding versions;
- expected type;
- generic evidence;
- branch proof assumptions;
- exact Self / conformance environment.

Therefore this is forbidden:

~~~text
ExpressionId -> TypedExpression
~~~

as a general probe memo.

## Reuse domains and owner

| Reusable subproblem | Implementation owner | SBUD requirement |
|---|---|---|
| subtype/assignability | opt.semantic.relation-context-memoization/004 | key includes relation mode + exact semantic authority; terminal states preserved |
| substitution/projection | opt.semantic.substitution-and-projection-rewrite-memoization | key includes substitution/binder/evidence context |
| call/generic inference | opt.semantic.inference-worklist-solver + opt.compile.inference-and-proof-work | key includes receiver/args/expected/evidence and candidate authority |
| conformance proof | opt.compile.inference-and-proof-work / existing generic evidence | only authority-compatible definitive results |
| coverage domain decomposition | opt.semantic.coverage-gadt-row-budget-scaling | exact subject/declaration authority |
| flow transfer | opt.semantic.cfg-worklist-loop-fixed-point-analysis | reuse only when input fixpoint key and transfer dependencies match |

opt.semantic.probe-local-semantic-reuse connects these to loop probes; it does not duplicate their internal cache.

## Resource semantics

A memo hit must not silently reset or bypass the root hard ledger.

Initial rule:

- cache construction work is charged normally;
- cache lookup/validation has explicit attributable work if material;
- reused definitive semantic facts do not need to replay all original search work merely to consume the same quota again;
- cache state may reduce cost, but not alter semantic truth.

This differs from SEMA010 guest-execution replay semantics. Do not mechanically copy static fuel replay rules into semantic query memoization.

## Exact key requirements

### Relation

At least:

- normalized operands;
- relation kind/direction;
- hierarchy/proof authority;
- relevant local assumptions.

### Call/inference

At least:

- call-site identity;
- receiver knowledge/local type;
- argument knowledge, labels and pack shape;
- expected type;
- generic/evidence environment;
- candidate-set authority/fingerprint;
- evaluation phase.

### Projection

At least:

- input type/projection;
- normalization mode;
- substitution;
- current exact evidence;
- conformance/witness/trait-surface authority.

## Negative-result policy

Do not durable-cache “missing/refuted” merely because one incomplete search failed.

A negative result is reusable only if the algorithm proves the search authority was complete for the exact key.

Never cache:

- Cancelled;
- BudgetExceeded;
- InternalFailure

as semantic proof results.

Blocked/recursive outcomes require explicit algorithm-specific policy.

## Publication isolation

Probe memo entries cannot directly publish:

- diagnostics;
- ExpressionAnalysis;
- PatternSiteResolution;
- call-boundary products;
- derivation/explanation IDs.

The final pass may reuse the semantic computation and reconstruct/publish source-owned products.

## Memory policy

Start with per-callable-query ephemeral memo scope. Release it when callable analysis ends.

Record:

- entry count;
- peak entries;
- hit/miss;
- retained scratch bytes if measurable.

Promote cross-query only through SemanticDb dependency authority, not ad-hoc process-global tables.

## Verification

Use loop fixtures where:

1. flow state reaches the same semantic key repeatedly — expect hits;
2. receiver refinement changes — expect call/relation miss;
3. expected type changes — expect inference miss;
4. conformance candidate set changes — expect proof miss;
5. branch assumption changes — expect proof/relation miss;
6. mutable local changes but unrelated expression inputs do not — only affected memo entries invalidate.

On scanner, report work saved by category independently of opt.semantic.cfg-worklist-loop-fixed-point-analysis block-transfer savings.

## Acceptance

- No unsafe ExpressionId-only cache.
- Reuse consumes existing SCO/OPT cache implementations.
- Flow-sensitive changes invalidate exact affected entries.
- Cache cannot turn exhausted/blocked work into proof.
- Per-callable memo memory is bounded and measured.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/checker/context.rs holds a scoped relation cache and query_generic_conformance_proof_cached; types/substitution.rs has per-rewrite memoization. The existing exact reuse slice records dependency replay.

Broader call/inference, coverage and transfer reuse need exact flow/authority keys and changing-input tests. Measure saved scanner work without caching whole expressions. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)
