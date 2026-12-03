# SBUD-005 — Reuse flow-invariant semantic work across probes

Priority: **P1**  
State: OPEN  
Depends on: SBUD-003  
Coordinates: SBUD-004, SBUD-006, OPT-006

## Problem

Even before the full CFG worklist migration, repeated loop probes can redo expensive semantic work whose relevant inputs are unchanged. A safe query-local memo can remove much of that cost. However, caching a whole TypedExpression by ExpressionId is unsound because Telos analysis is flow-sensitive.

## Candidate reuse domains

Prioritize operations with explicit, stable semantic inputs:

1. call candidate/resolution and generic inference for unchanged receiver, arguments, expected type and evidence;
2. type relations for identical normalized operand pair + relation mode + hierarchy/evidence authority;
3. projection normalization for identical type/projection + evidence/substitution/authority;
4. conformance proof for identical exact goal + proof authority;
5. match domain decomposition for an unchanged scrutinee type and declaration/enum/data authority;
6. static specialization/environment closure where query-purity markers permit it.

## Key design rule

A memo key must include every fact that can alter the semantic result.

For a call-site memo, for example, inputs may include:

- expression/call-site identity;
- receiver TypeKnowledge/local refinement;
- argument knowledge and labels/packs;
- expected type;
- generic evidence/substitution identity;
- dispatch/callable signature authority generations;
- evaluation phase.

Flow-sensitive facts that change must invalidate the entry.

Do not key only by ExpressionId or source range.

## Scope

Start with **ephemeral per-callable-query** memoization. This avoids inventing a second incremental cache and allows ordinary SemanticDb dependencies to remain the cross-revision authority.

Cross-query/shared memoization is out of scope until dependency provenance and memory bounds are explicit.

## Publication and diagnostics

Memo entries created during speculative probes may contain reusable semantic computations but may not directly publish:

- diagnostics,
- final ExpressionAnalysis rows,
- final PatternSiteResolution,
- final call/dispatch identity products.

The final pass must publish using stable source identity and exact current dependencies.

When diagnostics depend on provenance, preserve/merge the origin data required to produce the same final explanation.

## Resource semantics

A memo hit should charge the cost of validating/reusing the memo according to the budget policy selected after SBUD-003 measurements. It must never grant free unbounded traversal, and cache state must not change semantic outcomes.

Do not copy SEMA010's cold-fallback budget rule mechanically; query-semantic memo semantics must be designed for QueryBudget. Reuse the principle that cached and cold execution cannot disagree on terminal semantic classification.

## Source anchors

- **checker/context.rs::run_flow_probe**
- **checker/expression.rs** loop evaluate_step closures
- **checker/call.rs**
- **checker/inference.rs**
- **types/relation.rs**
- **types/projection.rs**
- **generic_evidence.rs**
- **checker/coverage/domain.rs / usefulness.rs**
- **types/outcome.rs::activity_marker** for query-purity observation where applicable

## Acceptance

- On the monolithic scanner, repeated probes show materially fewer inference/relation/projection/coverage units without changing loop-pass count.
- A flow refinement that changes receiver/argument knowledge invalidates the relevant call memo.
- Mutable binding writes, expected-type changes, generic evidence changes and conformance changes have negative tests proving no stale reuse.
- Query-local memo size is bounded and released when callable analysis completes.
- Cold and memoized final semantic products match exactly.
