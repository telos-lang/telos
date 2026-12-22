---
ticket_code: T0079
---

# opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes — Define resource ownership scopes and eliminate fresh-budget escapes

Priority: **P0 architecture**  
State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)  
Depends on: opt.semantic.preserve-resource-outcomes-and-budget-provenance  
Coordinates: opt.semantic.finite-grant-certification, opt.semantic.bounded-authoritative-relation-calls

## Objective

Make semantic resource authority explicit so call structure cannot accidentally change the hard amount of work the compiler is allowed to perform.

## Verified current-state mismatch

### Shared inside CheckerControl

`CheckerControl` owns `Rc<RefCell<QueryBudget>>` plus cloned cancellation. Ordinary child checker work and `run_flow_probe` share it.

### Copyable outside CheckerControl

`QueryBudget` derives `Copy`. DB/provider code can pass a copied budget to one operation and later pass the original to another.

### Fresh default islands

Production code also creates `QueryBudget::default()` / `CancellationToken::new()` in relation conveniences, impl/conformance normalization, type formation, row convenience APIs and some static semantic paths.

The critical distinction—new root vs child work—is not represented in the type system.

## Concrete authority escape to fix

Current flow join:

~~~text
FlowState::join_with_hierarchy
  -> reconcile_binding_contract
  -> check_knowledge_against_type
  -> QueryBudget::default()
  -> CancellationToken::new()
~~~

The outer loop probe shares CheckerControl, but contract reconciliation does not. Parent cancellation and usage therefore do not control all work in the probe.

## Target resource layers

See `../architecture/resource-model.md`.

Required semantics:

### Root hard authority

Created only by an explicit top-level semantic operation/service. Holds non-bypassable total work + cancellation.

### Query-local scope

A callable/DB query can have local counters/allowance and attribution. A child scope is created explicitly and shares the root authority.

### Algorithm-local scope

Relation pairs, SCC iterations, type depth, coverage/GADT/row limits reset according to their own algorithm contract without resetting root hard usage.

## API direction

Do not rely on `QueryBudget: Copy` to represent live consumed capacity.

Preferred staged direction:

1. treat existing `QueryBudget` at public root APIs as policy/config input;
2. construct a live shared resource authority at the root;
3. create explicit query meters/scopes from that authority;
4. migrate bounded semantic APIs to receive the live control/meter;
5. narrow/remove live-counter semantics from copyable configuration after migration.

Exact names are flexible; semantics are not.

## Fresh-budget classification

Every production `QueryBudget::default/new` or `CancellationToken::new` site must be classified:

| Class | Policy |
|---|---|
| compiler/session root | allowed |
| standalone immutable snapshot service | allowed if documented as new root |
| test fixture | allowed |
| child semantic operation | must inherit root |
| compatibility convenience API | cannot be used by authoritative semantic decisions |

High-priority source areas:

- `checker/flow/state.rs` + `checker/binding.rs`
- `types/relation.rs`
- `impls.rs`
- `generic_evidence.rs`
- `types/row_solver.rs`
- `types/annotation.rs`
- `checker/context.rs` static semantic evaluation
- `snapshot.rs`

## DB provider semantics

`query_callable_body_with_requirement` currently passes a copied `QueryBudget` to formal dependency checks and then passes the original copy to body analysis.

Define explicit behavior:

~~~text
root semantic authority
  -> dependency provider query scope
  -> callable body query scope
~~~

Each local scope may have fresh local counters. Both must debit one shared hard authority.

A provider fan-out cannot multiply the root hard ceiling.

## Cancellation

Cancellation is part of the same authority contract. Child semantic work must not create a new uncancelled token unless it is an intentionally independent root.

## Memo activity marker

Current QueryBudget activity is used for memo purity. Scope migration must not allow child work to happen while a parent marker falsely remains unchanged.

Required test:

~~~text
parent marker
  -> child query work/reset/grant
parent purity check
~~~

must report activity/impurity.

## Implementation sequence

1. Add root/query-scope control types while preserving current public API entry points.
2. Convert `CheckerControl` to wrap/query the new scope rather than owning isolated hard capacity.
3. Wire flow reconciliation to caller control.
4. Migrate DB child providers to explicit fork operations.
5. Classify/migrate fresh defaults across production source.
6. Add repository guard/allowlist tests.

## Acceptance

- Helper extraction/provider decomposition cannot multiply root hard capacity.
- Parent cancellation interrupts flow join/relation/conformance child work.
- Relation/SCC local counters retain reset semantics.
- No authoritative transitive semantic operation creates fresh hard authority.
- Root/service exceptions are documented and grep-auditable.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
