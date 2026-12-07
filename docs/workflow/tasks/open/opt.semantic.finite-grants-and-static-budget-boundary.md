# SBUD-009 — Make finite grants idempotent and preserve the StaticEvalBudget boundary

Priority: **P0 resource correctness**  
State: **PARTIAL / keyed grant implemented; certification pending**  
Depends on: SBUD-002  
Coordinates: SEMA010, SBUD-003, SBUD-012

## Current source reconciliation — 2026-12-06

Rank 1 fixed grant-ledger publication ordering, checked arithmetic, and exact terminal propagation; its two focused test groups passed. SBUD-009 remains partial because full probe/final identity, cancellation/retry, grant-metric reporting, and StaticEvalBudget boundary certification are still pending. See [Rank 1 evidence](../../../../plans/optimization/evidence/post-weave/rank-01-SCN-012.md) and [SCN-012](../semantic-compilation-next-wave/SCN-012-finite-grant-certification.md). The defect description below records the pre-fix behavior.

## Verified defect — grant depends on probe count

`checker/statement.rs` defines:

~~~text
STATIC_ITERATION_STEPS_PER_ITEM = 128
~~~

The finite exact `for` path calls `control.grant_steps(exact_items.len() * 128)` **inside** the loop `evaluate_step` closure.

That closure is invoked by:

- each fixed-point probe;
- possible convergence-exhaustion handling;
- final real pass.

One static iteration site can therefore enlarge `max_steps` repeatedly according to convergence behavior.

This makes resource availability non-deterministically coupled to analysis algorithm replay.

## Required grant semantics

A finite grant is local fairness allowance, not hard capacity.

Properties:

1. one grant per semantic static-iteration instance;
2. repeated application of same grant key is a no-op;
3. checked arithmetic;
4. root hard ceiling never increases;
5. root cancellation shared;
6. grant event attributable;
7. exact item count/extent must already be proven.

## Grant identity

Use a stable semantic key derived from available static iteration identity, likely including:

- body/callable;
- source iteration expression;
- `StaticIterationPathStep` for nested exact rows.

Do not key only by transient probe iteration.

If the grant can safely be computed once before entering `solve_loop_header`, prefer that simpler placement. Nested exact-row semantics still need distinct semantic instance handling.

## Current `grant_steps` behavior to retire

`QueryBudget::grant_steps` directly saturating-adds to `max_steps`.

Under the target architecture:

~~~text
root hard limit          unchanged
query local allowance    may increase once
grant registry           records site/key
~~~

Overflow must return/record resource exhaustion, not saturate toward `u64::MAX`.

## Static guest boundary

SEMA010 remains authoritative for static guest execution.

### StaticEvalBudget owns

- guest fuel;
- semantic allocation bytes;
- static call depth;
- guest residual construction.

### Query resource authority owns

- semantic/type reasoning surrounding static evaluation;
- projection/relations/inference invoked as compiler semantics;
- query-level cancellation/authority.

`StaticEvaluator` currently carries both an ambient `QueryBudget` and its own `StaticEvalBudget`. Preserve the conceptual separation.

## Residual accounting

`StaticResidualStore` accepts a generic `ResidualBudget` implemented by both QueryBudget and StaticEvalBudget.

Verified static evaluator paths pass `self.static_budget`.

SBUD-012 must classify remaining query-backed residual users. Do not remove the abstraction until caller inventory proves it unnecessary.

## Structural reflection

`StructuralReflectionProjector` can be constructed with or without a StaticEvalBudget/cancellation.

Audit every guest static-evaluation construction to ensure `.with_budget(...)` or equivalent root static control is attached. Standalone reflection services may intentionally be separate roots; document them.

## Tests

### Probe-independent grant

Force one exact static loop to converge in different probe counts. Assert identical grant amount/count.

### Nested exact rows

Distinct `StaticIterationPathStep` instances can receive distinct local grants; repeated probes of each cannot.

### Hard ceiling

Choose finite extent whose local requested allowance exceeds remaining hard capacity. Work must stop at hard authority.

### Overflow

Huge extent/cost multiplication fails closed with a resource terminal.

### Static boundary

Independently force:

- Query semantic step exhaustion;
- StaticFuel exhaustion;
- StaticSemanticBytes exhaustion;
- StaticCallDepth exhaustion;
- static residual exhaustion.

Reports must preserve distinct dimensions/authority.

## Acceptance

- Fixed-point replay cannot multiply allowance.
- Finite grants cannot increase hard capacity.
- Static guest resource semantics remain unchanged from SEMA010.
- Grant metrics appear in SBUD-003 output.

## Follow-up implementation detail (2026-12-06)

The grant failure ordering and ledger mismatch described in the earlier follow-up were fixed in Rank 1: the ledger now records the grant amount only after the checked budget update succeeds, and mismatched extents fail closed. The remaining certification gaps are listed above; this ticket is not closed by the focused grant tests alone.
