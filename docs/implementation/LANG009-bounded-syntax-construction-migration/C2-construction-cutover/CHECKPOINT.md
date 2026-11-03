---
id: LANG009.C2
program: LANG009
kind: checkpoint-record
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
requires:
  - LANG009.C1
---

# LANG009.C2 — construction selector cutover

## Objective and ownership boundary

Change primary class construction from historical `new(...)` to ordinary
class-object `call(...)`, migrate source call sites, remove privileged
`Class.new` semantics, and select parent initialization through canonical
construction products. Preserve one allocation, one receiver, and base-before-
derived initialization order.

This checkpoint does not redesign field lifecycle, runtime allocation policy,
constructor identity, or semantic ownership established in `LANG009.C1`.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
| --- | --- | --- | --- | --- | --- |
| `LANG009.C2.P1` | Switch primary construction products to class-side `call` | PROPOSED | NOT_STARTED | UNVERIFIED | Pending Gate A. |
| `LANG009.C2.P2` | Migrate `Type.new`/`super.new`; implement canonical parent initializer selection; remove `Class.new` privilege | PROPOSED | NOT_STARTED | UNVERIFIED | Pending P1. |
| `LANG009.C2.P3` | Source/API migration, `new` census, artifact and cross-layer closure | PROPOSED | NOT_STARTED | UNVERIFIED | Pending P1/P2. |

## Inherited invariants

- Construction metadata attaches to callable identity; selector identity stays
  `owner + DispatchSide + Selector`.
- A primary initializer publishes class-side `call(...)` and a paired hidden
  instance initializer.
- Source `init Self(...)` and `deriving Init` already publish `call(...)` in
  Gate A. `DataPrimary`, `DefaultOnly`, and core `Class.new` remain transition
  compatibility owners until this checkpoint's cutover.
- The factory allocates exactly once and invokes the paired initializer on that
  object.
- `super(...)` selects a direct-parent construction product and runs it on the
  current receiver; it does not allocate.
- `new` remains legal as an ordinary user-defined selector.
- Constructor classification never depends on the spelling `new`.

## Verification and active plan

No work has started and no verification has run. Activate this checkpoint only
after `LANG009.C1` is complete.
