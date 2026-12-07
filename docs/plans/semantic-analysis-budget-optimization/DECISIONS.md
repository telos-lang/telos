# Decisions — semantic-analysis budget optimization

These are planning decisions for the SBUD workspace. They do not replace language specifications or canonical implementation records.

## D1 — Resource exhaustion is operational, never semantic refutation

`Cancelled`, `BudgetExceeded`, `Blocked` and `InternalFailure` may prevent a semantic proof from completing. None is evidence that a subtype relation is false, a row is incompatible, a trait constraint is unsatisfied, an impl is inapplicable, or an enum requirement is invalid.

Every authoritative path must preserve this distinction until a caller with explicit policy handles it.

## D2 — Keep a non-bypassable hard authority distinct from local allowances

The target resource model separates:

- root hard resource authority;
- per-query/callable allowance and attribution;
- algorithm-local caps.

A child operation may reset its local relation/SCC/search counters. It may not reset or replace the root hard ledger.

## D3 — Copying a policy must not copy resource capacity

The current `QueryBudget: Copy` representation makes it too easy for provider boundaries to duplicate mutable usage state. The target model must make creation of new hard authority explicit.

Compatibility values may remain copyable as **policy/configuration**, but a live meter/ledger that represents consumed capacity must have shared/non-copying authority semantics.

## D4 — Finite-work grants are local fairness, not hard-cap expansion

Known finite work can receive a larger local allowance so it does not starve later semantic work. Such a grant:

- is idempotent for one semantic work instance;
- is derived with checked arithmetic;
- cannot increase the root hard ceiling;
- is attributed by site/reason;
- is independent of fixed-point probe count.

## D5 — Do not globally raise 10,000 as the fix

The default may eventually be recalibrated from evidence, but only after:

1. parent-control escapes are closed;
2. repeated loop/source replay is removed;
3. major work categories are measured;
4. supported stress fixtures are established.

A threshold change without work-removal evidence is policy tuning, not optimization.

## D6 — Existing FlowGraph remains the topology authority

Do not create a second CFG for budget optimization. Extend the existing graph with the source/transfer attachment necessary for dataflow execution.

A `FlowNodeId` must become resolvable to the semantic transfer operation it represents; topology alone is insufficient.

## D7 — Stabilization and publication remain separate

Flow fixed-point probes must not publish speculative diagnostics, expression identities, pattern products or final call resolution.

The target solver may cache/reuse semantic subwork during stabilization, but final authoritative publication happens against stable flow inputs.

## D8 — Reuse SCO algorithms; SBUD owns their resource contract

- inference worklist/provenance locality: opt.semantic.inference-worklist-solver/opt.semantic.inference-provenance-local-merge;
- relation memoization/traversal: opt.semantic.relation-context-memoization/opt.semantic.borrowed-relation-views-and-scratch-elision;
- row transaction/normalization/shape temporaries: opt.semantic.row-solver-transaction-journal/opt.semantic.row-normalization-and-lacks-index/opt.semantic.row-unification-streaming-diff;
- substitution/projection reuse: opt.semantic.substitution-and-projection-rewrite-memoization;
- broad observability: opt.runtime.allocation-and-memory-observability/opt.runtime.observability-and-performance-qualification.

SBUD tickets specify how these mechanisms interact with hard authority, terminal outcomes, loop probes and budget reporting. Do not build parallel caches/worklists.

## D9 — Production semantic paths must not use boolean/unbounded relation wrappers

Convenience `is_subtype` and unbounded relation wrappers may exist for isolated/test/public convenience use where their lossy policy is explicit.

Authoritative checker, flow, conformance, trait, enum, GADT and diagnostic decisions must consume bounded structured relation outcomes under the caller's control.

## D10 — StaticEvalBudget remains guest-execution authority

SEMA010 remains authoritative for static guest:

- fuel;
- semantic bytes;
- static call depth;
- guest residual construction.

Query resource control continues to bound semantic/type reasoning surrounding static execution. Shared reporting vocabulary does not imply shared ownership.

## D11 — Every configured budget dimension needs a complete contract

For every active dimension document:

- owner;
- scope;
- reset rule;
- charge sites;
- overflow behavior;
- terminal propagation;
- observability;
- regression test.

An inert configured field such as current `max_diagnostic_notes` must be implemented from a real requirement or retired from active query policy.

## D12 — Budget detail is operational sidecar data unless proven semantic

Exact usage counts, dominant work category and last charged source site should not automatically enter semantic product fingerprints.

Prefer an operational observation/report sidecar around canonical semantic products. A policy threshold change must not alter the fingerprint of a successfully completed semantic result.

## D13 — Cache state may change cost, never semantic truth

Query-local memoization may reduce work. A cache hit cannot turn a previously budgeted/blocked/unknown proof into a semantic success unless the underlying complete proof would also succeed under the same resource authority.

Definitive proof reuse must be keyed by all semantic authority inputs.

## D14 — Large-function support is a compiler property, not a style rule

Helper extraction can improve source design and incremental granularity, but it must not be the required workaround for ordinary finite valid source that fits the supported resource envelope.
