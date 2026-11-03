---
id: LANG009.C1.P3
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P1
follows: LANG009.C1.P1
supersedes: null
---

# LANG009.C1.P3 — Maintained declaration-source migration

## 0. Executor contract

Migrate maintained declaration syntax after the new AST forms exist and before
the old attribute authority is removed. Do not rewrite construction call sites
in this plan. Do not add or run tests/build checks during this migration.

## 1. Goal

Replace maintained `@class`, `@constructor`, and `@construct` declarations with
their canonical syntax while preserving ordinary `new` methods and all call
sites for Gate B.

## 2. Checkpoint acceptance objective

This plan completes the maintained-source declaration layer of Gate A. Tooling
presentation and the final exact census remain in later checkpoint work.

## 3. Repository grounding

Prepared against `/Users/altunhasanli/telos-lang/telos`, branch `main`, starting
revision `74d6ff508`. The active tree already contained the LANG009 AST/parser
foundation when this migration began.

## 4. Normative authority

- TDR-0105 defines the canonical declaration syntax.
- The supplied LANG009 brief requires syntax-aware migration and explicitly
  defers semantically resolved `.new` call-site edits to Gate B.
- The active `.telos` corpus is the migration target. Archived
  `packages/hypothesis/archive/**` sources and historical type-design documents
  are excluded from the maintained-source census.

## 5. Fixed invariants

- `Self.` marks class-side declarations; ordinary declarations remain
  instance-side.
- `@constructor new(...)` becomes `init Self(...)`; named construction
  declarations become `init Self.name(...)`.
- A class-level `@construct` would become `deriving Init` only when it has that
  exact legacy meaning.
- User-defined `new` methods and all `.new(...)` invocations remain unchanged.
- Do not use regex-only rewrites or alter source comments without reason.

## 6. Work completed

Declaration migrations were applied to canonical Universe source, UUID/NanoID,
SheetCalc, the remaining assigned package trees, examples, parser/manual
fixtures, and the SlotMap README's current-conventions summary. The scoped
agents reported no ambiguous declaration forms. Universe had no exact
`@construct` declarations. Source call sites remain for Gate B.

## 7. Explicitly deferred

- Semantically resolved `Type.new(...)`, callable references to constructor
  products, and `super.new(...)` remain Gate B work.
- Historical type-design documents and archived source remain unchanged.
- No tests or build checks were run; verification remains `UNVERIFIED`.

## 8. Completion records

See [walkthrough](./LANG009.C1.P3-walkthrough.md) and
[handoff](./LANG009.C1.P3-handoff.md).
