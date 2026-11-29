# Const data

Status: **authoritative for Telos NEXT**, ratified 2026-11-29.

## 1. One data model

`const data` is an explicit data declaration whose values may participate in both
compile-time/static evaluation and ordinary runtime execution.

It is not a separate descriptor category, pseudo-value model, or compile-time-only
object system.

Every `const data` declaration obeys the same laws as `data` for:

- structural components and logical slots;
- synthesized final getters;
- hidden slot-only components;
- constructor visibility and defaults;
- initialization and partial self;
- decomposition/projection authority;
- exact type identity, equality, and hashing;
- ordinary behavior and method references.

## 2. Static-domain participation

The `const` declaration modifier makes the data declaration eligible for
construction and evaluation in the static domain, subject to the general const/static
evaluation rules for its argument values, defaults, initializers, and invoked
behavior.

The same exact data type may also be constructed, passed, stored, reflected, and
executed at runtime.

No semantic conversion to a different runtime data type occurs when a statically
constructed value crosses into runtime execution.

## 3. Identical initialization semantics

Static and runtime construction must observe the same:

- argument admission;
- call-site explicit-expression order;
- default suppression;
- declaration-order default evaluation;
- definite-initialization rules;
- restricted partial-self rules;
- complete-state publication boundary.

A compiler may precompute, intern, canonicalize, erase materialization, or directly
project statically known components only when those transformations are
observationally equivalent to the ordinary data semantics.

## 4. Behavior and getter identity

A synthesized getter on `const data` remains an ordinary final method in the
language model. Exact and bound references denote that method normally.

Compile-time evaluation may fold a getter send to its logical-slot value because the
getter is final; this is an optimization, not a different member model.

## 5. Runtime availability

`const data` does not imply that every operation on the type is statically
evaluable. Individual behavior remains subject to the general const-call contract.

Conversely, static eligibility does not remove runtime availability.

## Normative invariants

| ID | Requirement |
|---|---|
| `CONST-DATA-ONE-MODEL` | Const data uses the ordinary data structural/value model. |
| `CONST-DATA-DUAL-DOMAIN` | Eligible values can participate in both static and runtime execution. |
| `CONST-DATA-SAME-INIT` | Static/runtime construction have identical initialization semantics. |
| `CONST-DATA-SAME-MEMBERS` | Getter and behavior identity do not change across domains. |
| `CONST-DATA-OPT-EQUIV` | Static lowering/canonicalization must preserve observable data semantics. |
