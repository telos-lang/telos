---
id: LANG009.C1.P2
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P1
  - LANG009.C1.P3
follows: LANG009.C1.P3
supersedes: null
---

# LANG009.C1.P2 — Retire declaration-attribute authority

## 0. Executor contract

Remove `@class`, `@constructor`, and `@construct` from semantic authority after
the maintained declaration migration. Preserve the accepted source model and
targeted migration diagnostics. Do not add or run tests/build checks during this
plan. Modify existing fixtures only when they still assert the retired source
model.

## 1. Goal

Delete legacy declaration-attribute classification from the AST/compiler path
and ensure semantic/tooling consumers use canonical syntax and products.

## 2. Checkpoint objective

This plan closes the attribute-authority portion of Gate A. It does not close
tooling/API presentation or the Gate A source census, and it does not begin the
Gate B construction-selector migration.

## 3. Repository grounding

Prepared against `/Users/altunhasanli/telos-lang/telos`, branch `main`, with
`LANG009.C1.P1` and `LANG009.C1.P3` implemented but unverified. Re-read the live
AST, attribute registry, and semantic consumers before editing.

## 4. Normative authority

- TDR-0105 and the effective source/member/property specifications define the
  replacement syntax and products.
- The maintained source migration precedes deletion of old authority so that
  the exact old spellings can produce a deliberate diagnostic without being
  used to form semantics.

## 5. Fixed architecture

```text
declaration head / init / deriving
        ↓
syntax-owned AST category and side
        ↓
canonical DispatchSide, callable identity, property/initializer product
        ↓
lowering and presentation
```

No source attribute scan may fill in member side, construction identity, or
property storage. Retired spellings may produce errors; they may not influence
semantic products.

## 6. Ownership

- `telos-ast/src/ast.rs` and parser diagnostics: remove the three legacy
  `BuiltinAttr` variants while recognizing their exact spellings only for
  targeted migration errors.
- `telos-core/src/compiler/attributes.rs`: remove their expanders and registry
  entries. Preserve unrelated attributes and existing `@data` behavior.
- `telos-semantic/src/**` and focused existing semantic fixtures: remove any
  old attribute-based side/constructor assertion. Use canonical AST side and
  initializer products.
- `telos-core/bin/gen-core-table/main.rs` is already updated to use direct
  syntax side and initializer products.

## 7. Invariants

- `INV-01`: `MemberSideSyntax` is the only source-side authority.
- `INV-02`: `InitializerDef` and `ConstructorInitializationProduct` carry
  construction intent and identity.
- `INV-03`: a stored-property product carries its one backing `FieldId` and
  accessor identities.
- `INV-04`: retired attributes cannot change any of INV-01 through INV-03.
- `INV-05`: ordinary user-defined `new` remains an ordinary selector.

## 8. Non-goals

- Do not migrate `Type.new(...)` or `super.new(...)` call sites.
- Do not remove unrelated decorators such as `@data`, `@get`, `@set`, contracts,
  or invariants.
- Do not redesign construction ownership, allocation, or initialization
  lifetime.

## 9. Verification budget

No tests or build checks are authorized in this continuation. Do not broaden
verification. Record the earlier failed AST check and retain
`UNVERIFIED` status.

## 10. Tasks

### T1 — Retire AST built-in attribute variants

Remove `BuiltinAttr::{Class, Constructor, Construct}` and their parse/name/list
entries. Retired spellings may be recognized only to issue a targeted
migration diagnostic; they must not form a class side, initializer, or derive
request. Update existing parser fixtures only when they encode the old
authority.

**Acceptance:** new source syntax produces direct AST side/category fields;
legacy spellings produce a targeted diagnostic and no semantic side effect.

### T2 — Remove compiler expanders

Delete the three attribute expanders and registry entries. Remove any fallback
classification that recognizes `@class`, `@constructor`, or `@construct`.
Preserve unrelated attribute handling.

**Acceptance:** production compiler code has no expander or semantic branch for
these three legacy attributes.

### T3 — Close semantic probes and existing fixtures

Search semantic/compiler/editor consumers for attribute-name checks that infer
class side or construction. Remove them or migrate existing fixtures to direct
syntax side and initializer products.

**Acceptance:** no production consumer reconstructs these facts from legacy
attribute names.

## 11. Explicitly deferred

- LSP completion, signature, TelosDoc/API presentation, and exact Gate A census
  are tracked as checkpoint follow-up work.
- No tests/builds are run; final verification remains `UNVERIFIED`.

## 12. Completion records

At completion, update `C1-declaration-syntax/CHECKPOINT.md` and create the
normal walkthrough and handoff for this plan.
