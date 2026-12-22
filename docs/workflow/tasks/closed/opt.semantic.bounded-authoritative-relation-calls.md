---
ticket_code: T0088
---

# opt.semantic.bounded-authoritative-relation-calls — Remove unbounded/boolean relation wrappers from authoritative semantic decisions

Priority: **P0 correctness**  
State: CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)  
Depends on: opt.semantic.preserve-resource-outcomes-and-budget-provenance  
Coordinates: opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, opt.semantic.flow-state-work-and-memory-accounting, opt.semantic.relation-context-memoization/004

## Problem

`telos-semantic/src/types/relation.rs::is_subtype` currently:

1. creates `QueryBudget::default()`;
2. creates `CancellationToken::new()`;
3. calls the bounded subtype checker;
4. returns only `.is_proven()`.

This collapses:

~~~text
Refuted
Blocked
Cancelled
BudgetExceeded
InternalFailure
~~~

to one `false`.

The unbounded `check_knowledge_against_type` similarly creates fresh control, although it preserves a richer assignability result.

This violates the existing SEMA002 semantic-authority guidance: production checker transfer must use caller control, and failure to prove must not become proof of falsehood.

## Verified authoritative uses

### `checker/flow/transfer.rs`

Uses `is_subtype` during flow refinement/contradiction logic.

Required migration: relation outcome must be able to terminate/mark transfer as operationally blocked rather than silently taking the false branch.

### `checker/binding.rs`

`reconcile_binding_contract` calls unbounded `check_knowledge_against_type`. Flow joins/widening transitively use this.

Required migration: pass caller control and preserve relation terminal.

### `traits.rs`

Generic constraint/equivalence formation uses boolean subtype decisions. Current false can produce `ConstraintUnsatisfied`.

Required migration: source constraint failure only on genuine Refuted.

### `impls.rs`

Constraint implication/applicability uses boolean subtype checks.

Required migration: Budget/Cancelled/Blocked cannot become `NotApplicable`.

### `enum_requirements.rs`

Return compatibility uses boolean subtype and can emit incompatibility.

Required migration: resource terminal cannot emit `EnumRequirementIncompatible`.

### `checker/associated.rs`

Owner/GADT compatibility uses boolean subtype equivalence.

Required migration: resource terminal cannot emit owner conflict.

### `checker/sequence_literal.rs`

Spread element expected-type check uses boolean subtype.

Required migration: resource terminal cannot emit initializer mismatch.

### `checker/context.rs`

`local_type_is_soundly_widenable` uses `is_subtype`; migrate to control-aware decision.

## API strategy

### Checker-owned callers

Prefer existing `CheckingContext` methods:

- `check_subtype_with_generic_evidence`;
- `check_knowledge_against_type`;
- `control.relation(...)`.

Do not bypass lexical generic evidence when the caller currently relies on it.

### Non-checker semantic modules

Accept a narrow control/meter parameter or structured relation callback from the owning query.

Do not make every module depend on the full CheckingContext.

### Convenience wrappers

They may remain only if:

- docs state they create standalone default control and are lossy;
- authoritative production modules do not call them;
- tests/public utility callers explicitly accept that policy.

Consider renaming to make loss visible, but API compatibility is a separate decision.

## Result typing

Where a current bool is insufficient, introduce an internal result such as conceptually:

~~~text
SemanticPredicate<T>
  Proven(T)
  Refuted
  Blocked(reason)
  Cancelled
  BudgetExceeded(report)
  InternalFailure
~~~

Reuse existing `RelationOutcome` where practical rather than inventing another sum.

## Migration safety

Do not mechanically replace `is_subtype` with `check_subtype_bounded(...).is_proven()`; that preserves the terminal-collapse bug.

Each caller must classify all relation outcomes.

## Tests

For every authoritative category above:

- genuine proven relation => existing behavior;
- genuine refuted relation => existing semantic error/no refinement;
- zero/tiny budget => BudgetExceeded, no semantic error;
- cancelled token => Cancelled, no semantic error;
- blocked relation => blocked/unknown policy, not refuted.

## Repository guard

After migration, run:

~~~text
rg '\bis_subtype\('   telos-semantic/src/checker   telos-semantic/src/traits.rs   telos-semantic/src/impls.rs   telos-semantic/src/enum_requirements.rs
~~~

Classify every remaining hit.

Also audit direct unbounded:

~~~text
rg 'check_knowledge_against_type\(' telos-semantic/src
rg 'check_assignability\(' telos-semantic/src
~~~

## Acceptance

- No authoritative semantic rejection depends on a lossy boolean relation wrapper.
- Flow reconciliation uses parent control.
- Parent cancellation/budget propagates through relation consumers.
- Structured relation terminals remain visible to opt.semantic.preserve-resource-outcomes-and-budget-provenance/query status.

## Plan ownership

[Plan](../../plans/optimization/semantic/analysis-budget/README.md) · [Ticket register](../../plans/optimization/semantic/analysis-budget/tickets/README.md)
