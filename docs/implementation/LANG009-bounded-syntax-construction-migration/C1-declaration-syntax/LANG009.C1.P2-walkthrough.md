---
id: LANG009.C1.P2
kind: implementation-walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P2 — Retire declaration-attribute authority

## Outcome

Removed `@class`, `@constructor`, and `@construct` from the builtin AST
attribute set and compiler attribute registry. The parser recognizes those
spellings only to emit targeted migration diagnostics, then returns no
attribute for them. The compiler test oracle now classifies class-side members
from the syntax-side field instead of falling back to an attribute-name scan.
Semantic fixtures that still expressed the retired declaration model were
migrated to `Self.` member heads and `init Self` declarations.

The fixed architecture remains: declaration syntax owns side and initializer
intent; canonical callable and construction products carry those facts into
later phases. The `@data` path and unrelated attributes remain supported.

## Work completed

- Removed the three retired variants from `BuiltinAttr`, its `ALL`, name, and
  parse tables.
- Kept exact-spelling diagnostics in the parser for all three retired forms.
- Removed their compiler expanders and registry entries while retaining
  unrelated decorators and canonical derivation handling.
- Removed the remaining class-side attribute fallback from
  `lowering_scenarios.rs`.
- Migrated semantic probes and fixtures that asserted class-side or
  constructor behavior through the retired attributes.
- Preserved `.new(...)` call sites and the remaining `DataPrimary`,
  `DefaultOnly`, and core `Class.new` compatibility paths for Gate B.

## Verification

- No tests or builds were run, as required by the plan.
- `git diff --check` passed for the AST, compiler, and semantic paths reviewed
  for this plan. This establishes whitespace hygiene only.
- A scoped source search found no production attribute-name classifier or
  `BuiltinAttr` variant for these three spellings in the AST, compiler, or
  semantic implementation. Exact spellings remain in parser migration
  diagnostics. Parser trait checks still mention legacy names in a guard, but
  retired attributes no longer enter the parsed attribute list, so that guard
  does not provide semantic authority.
- Verification remains `UNVERIFIED`; no behavioral claim is made from the
  whitespace or source-search checks.

## Deferred work

Presentation and exact maintained-source census remain in P4. Construction
selector migration, including `.new(...)`, `super.new(...)`, and removal of
the core `Class.new` path, remains in C2. These deferred items are not evidence
against P2's attribute-authority scope.
