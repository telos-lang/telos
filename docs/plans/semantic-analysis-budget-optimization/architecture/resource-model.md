# Target semantic resource-control model

This document defines the architecture required by opt.semantic.preserve-resource-outcomes-and-budget-provenance/002/003/009/011/012. Exact private Rust type names may change, but the ownership semantics are fixed.

## 1. Problem with the current shape

Today `QueryBudget` simultaneously represents:

- configured limits;
- mutable usage;
- local relation/SCC counters;
- residual count;
- a memo-purity activity epoch.

It is also `Copy`.

Within `CheckerControl`, an `Rc<RefCell<QueryBudget>>` makes usage shared. Outside that wrapper, copying the value or constructing a default creates an independent pool. Therefore resource authority is an emergent property of call structure, not an explicit compiler contract.

## 2. Required layers

### Layer A — immutable resource policy

A copyable policy/configuration value describes defaults:

~~~text
SemanticResourcePolicy
  hard_work_limit
  query_work_allowance
  relation_pair_limit
  scc_iteration_limit
  type_depth_limit
  residual/query-specific limits
  ...
~~~

It is configuration, not consumed capacity.

Existing public APIs that accept `QueryBudget` may be migrated incrementally by interpreting that value as input policy at the root boundary.

### Layer B — shared root authority

One root operation owns a non-bypassable live ledger and cancellation source:

~~~text
SemanticResourceAuthority
  policy
  hard_work_used
  cancellation
  root attribution / optional memory ledger
~~~

All child queries and algorithm scopes share this authority.

The current checker is single-threaded; `Rc<RefCell<_>>`-style ownership is acceptable initially. Do not force `Arc<Atomic*>` merely for hypothetical parallelism. opt.semantic.parallelism-prerequisites can adapt the synchronization strategy later without changing semantics.

### Layer C — query-local meter

Each independently observable semantic query/callable gets local counters:

~~~text
SemanticQueryMeter
  authority: shared SemanticResourceAuthority
  local_work_used
  local_work_allowance
  relation_pairs_for_current_relation
  scc_iterations_for_current_fixpoint
  query activity epoch
  attribution ledger
  finite grants applied
~~~

Creating a child query uses an explicit operation such as conceptually:

~~~text
parent.fork_query_scope(query_key)
~~~

The child receives fresh **local** counters/allowance and the same root authority/cancellation.

There must be no equivalent of “copy live meter to mint another full hard pool.”

### Layer D — algorithm scopes

Relations, inference fixed points, coverage, GADT and row searches create nested scopes that reset only their own local limits:

~~~text
query.begin_relation_scope()
query.begin_inference_fixpoint()
query.begin_coverage_scope()
~~~

Every meaningful work charge also debits the root hard ledger.

## 3. Charge semantics

For one unit of semantic work:

1. check cancellation;
2. derive/record `SemanticWorkKind`;
3. debit root hard work;
4. debit applicable query/local allowance;
5. debit algorithm-local dimension if relevant;
6. return an exact terminal report on the first exceeded dimension.

Do not mutate semantic stores after an operation has already determined that its required resource charge cannot be admitted.

## 4. Work attribution

Initial `SemanticWorkKind` categories:

~~~text
CallableTransfer
LoopProbeTransfer
RelationStep
InferenceConstraint
InferenceVariableOrBound
ProjectionNormalization
GenericProof
CoverageUsefulness
CoverageInhabitation
GadtProof
RowSolver
FlowJoinEntry
FlowWidenEntry
FlowFixpointKeyEntry
StaticSemanticSpecialization
QueryResidualConstruction
Other
~~~

Keep each existing step at weight 1 during the first instrumentation phase. Structural flow counters can initially be observational rather than charged until opt.semantic.flow-state-work-and-memory-accounting chooses a cost model.

## 5. Terminal result

A budget terminal needs two conceptual layers:

### Stable classification

~~~text
BudgetExceeded
Cancelled
~~~

This can participate in semantic/query status and publication safety.

### Operational detail

~~~text
SemanticControlReport
  BudgetReport
  root/query identity
  work kind
  source site
  loop/probe scope
  category totals
  finite grants
~~~

Prefer attaching this to query execution / `ObservedCallableAnalysis` rather than hashing exact usage into canonical semantic fingerprints.

## 6. Terminal precedence

Define one shared mapping from expression/control terminal to callable/query terminal.

Required precedence for operational completion:

~~~text
InternalFailure
Cancelled / BudgetExceeded        # exact policy ordering may be chosen, neither becomes Blocked
Blocked
Complete/Partial
~~~

Do not silently turn `BudgetExceeded` into `Blocked` because a downstream publication sidecar was unsettled.

If both cancellation and budget exhaustion are observed, choose a deterministic precedence and test it. The detail report should preserve the first authoritative stop reason when possible.

## 7. Relation API contract

Authoritative relation functions return structured outcomes.

Allowed pattern:

~~~rust
control.relation(|budget, cancellation| {
    check_subtype_bounded(store, hierarchy, left, right, budget, cancellation)
})
~~~

Forbidden in authoritative paths:

~~~rust
if is_subtype(...) { ... } else { emit_source_error() }
~~~

unless `is_subtype` itself has been redesigned to use the caller's control and preserve non-proof terminals through a richer return type.

## 8. Flow-state contract

Flow joins/widening need access to caller control because contract reconciliation may require relations.

Preferred mechanical options:

~~~text
FlowState::join_with_control(..., &CheckerControl)
FlowState::widen_loop_state_with_control(..., &CheckerControl)
~~~

or pass a narrow relation/control facade.

Do not let the flow lattice depend on a hidden fresh default budget.

Structural flow work should expose element-count counters even before it becomes a hard charged dimension.

## 9. Finite grant contract

A finite grant is represented as an idempotent local allowance event:

~~~text
FiniteGrantKey
  callable/body
  source expression
  static iteration semantic path

FiniteGrant
  key
  reason = ExactStaticIteration
  extent
  requested local units
~~~

Applying the same key twice in one query scope has no effect after the first application.

A grant never increases `hard_work_limit`.

Use checked arithmetic; overflow returns a resource terminal rather than saturating the allowance toward infinity.

## 10. Memo-purity activity

Current `QueryBudget::activity_marker` is used to prove a scope did not perform query-budget activity.

The migration must preserve this contract. Any operation that can change query/resource semantics—including a local scope reset or finite grant—must advance the appropriate activity epoch.

A child query's activity must not falsely prove its parent scope pure. Either:

- activity is shared/root-monotonic for purity purposes; or
- parent observes child scope activity explicitly.

Choose and test one model before changing memo reuse.

## 11. Static evaluation boundary

One static evaluation can have both:

- semantic/query control for type relations, projection proof and surrounding compiler work;
- `StaticEvalBudget` for guest execution work.

These are parallel authorities with different meanings, not duplicate counters.

Nested static evaluator calls already move/share the root StaticEvalBudget; preserve SEMA010's cache-independent execution semantics.

## 12. Migration sequence

1. Introduce structured terminal sidecar and fix terminal propagation.
2. Introduce explicit root authority/query scope without changing default numeric limits.
3. Wire checker/flow/relation child work to it.
4. Remove authoritative unbounded relation calls.
5. Make finite grants idempotent/local.
6. Add attribution.
7. Migrate loop dataflow and solver optimizations.
8. Recalibrate policy only after qualification.

This ordering deliberately fixes correctness/authority before performance.
