---
id: LANG009.C1.P1
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on: []
follows: null
supersedes: null
---

# LANG009.C1.P1 — AST and semantic foundation

## 0. Executor contract

Implement the source representation and first consumers for Gate A. Adapt
mechanical details to the live tree; preserve the semantic owners below. Keep
changes in assigned crate areas and do not revert concurrent work. Do not add or
run tests during this task. One `cargo check -p telos-ast` was attempted during
initial integration; the first parser-local error was fixed, and the follow-up
failed only in then-incomplete structural-hash and selector integration. Those
files have since been updated, but no check has been rerun.

## 1. Goal

Represent the new declaration syntax directly in the AST and route its member,
property, and initializer meaning through canonical semantic products.

## 2. Checkpoint acceptance objective

This plan advances Gate A but does not complete it. Gate A is complete only
after execution paths, maintained source, formatter/LSP/API presentation, and
the retired-attribute census are closed by later plans.

## 3. Repository grounding

```text
repository: /Users/altunhasanli/telos-lang/telos
branch: main
revision: 74d6ff508
relevant predecessor: LANG002 language-transition plans; no direct predecessor
```

The starting tree was clean. Current parser AST has `is_static`, a method-based
constructor flag, block/declaration-only member bodies, delegated-accessor
syntax, and no first-class expression-position `Self`.

## 4. Required reads before implementation

- Root `AGENTS.md` and `docs/workflow/implementation-record-lifecycle-convention.md`.
- `LANG009.C1/CHECKPOINT.md` and this plan.
- The user-supplied bounded syntax and construction migration brief.
- `docs/specs/README.md` and effective specs named in the brief.
- `docs/decisions/retired/0051-constructors-are-ordinary-class-side-methods.md`
  and `0072-class-and-constructor-decorator-canon.md`.
- Live AST/parser, semantic signature formation/session publication, and core
  declaration/attribute lowering paths.

## 5. Normative authority

The user-supplied brief is the explicit target contract for this migration and
supersedes the current accepted constructor/decorator model through a new
decision record. Existing semantic identities and initialization lifecycle
remain authoritative unless the brief explicitly changes source selection.

## 6. Takeover state

The semantic crate already publishes `ConstructorInitializationProduct` with
factory/initializer `CallableId`s, field-input fingerprint, defaults, and
parameter-to-field mapping. Semantic signatures already distinguish
`DispatchSide::Instance` and `DispatchSide::Class`. Record literal and record
pattern punning already exist; nominal record construction punning is missing.

## 7. Fixed / mechanically flexible / verify-first

### FIXED

- AST uses syntax-owned `MemberSideSyntax`; it must not import semantic
  `DispatchSide`.
- Semantic formation converts syntax side to `DispatchSide` once.
- `init` is a distinct source declaration category and retains the existing
  constructor product model.
- Stored properties have one semantic product connecting backing `FieldId` and
  getter/optional setter `CallableId`.
- New syntax never desugars into retired attributes.
- Class call methods and initializers share selector identity and collide.

### MECHANICALLY FLEXIBLE

- Private helper names, parser decomposition, AST source-range field placement,
  semantic table layout, and generated accessor implementation details.
- Exact enum payload names may follow existing crate conventions while keeping
  the three backing modes distinguishable.

### VERIFY-FIRST

- Existing member parsing and declaration-category disambiguation around `=`.
- Existing artifact schemas and wire mappings for constructor origins.
- Whether downstream static evaluation already handles expression bodies.

## 8. Work units

### T1 — Syntax-owned declaration products

Add explicit member side, first-class initializer, expression member body,
derivation syntax, and stored-property/backing syntax. Add a real expression
representation for class-side `Self`.

### T2 — Parser formation

Parse `Self.` and `self(...)`/`Self(...)` heads, `init Self(...)` and
`init Self.name(...)`, header `deriving`, fused `via`, consistent `mut`
placement, call/tuple `_: name` puns, and nominal record construction puns.
Parse declaration category before assigning meaning to `=`. Reject initializer
expression bodies and authored result types.

### T3 — Semantic identity projection

Use syntax side for dispatch identity. Publish stored-property and initializer
facts through canonical semantic products. Keep ordinary class-side `call`
methods distinct in meaning but unified in selector collision checks.

### T4 — Initial compiler consumers

Adapt compiler/native declaration projection to consume the new AST and semantic
products. New primary initializer declarations use the target class-side
`call(...)` identity. Preserve allocate-once construction and isolate the
historical `Class.new` path and remaining `.new` call-site migration for Gate B.

## 9. Acceptance criteria

- New syntax forms are represented directly, without attribute desugaring.
- No new class-side or constructor identity is inferred from spelling.
- Stored-property backing is represented as implicit, existing, or fused.
- Semantic property accessors refer to one canonical backing field.
- Initializer signatures attach to `ConstructorInitializationProduct`.
- Parser preserves established category-sensitive `=` behavior.
- Gate B compatibility is isolated; `new` selector migration is not mixed into
  this plan.

## 10. Verification budget

Do not add or run tests during this execution. Record the AST crate check above
as an incomplete, failing integration attempt; it does not establish a build
result. Any later user-authorized validation should begin with exact parser and
semantic discriminators, then expand only as required.

## 11. Stop and consult

Stop before editing if any of these occurs:

- the AST API would need semantic IDs or semantic crate dependencies;
- the existing constructor product cannot represent the requested initializer
  without changing stable identity or allocation/receiver lifetime;
- class and instance call selectors require separate collision spaces;
- property exposure cannot be represented without duplicate storage authority;
- a semantic rule conflicts with a ratified decision beyond the user-ratified
  migration target.

## 12. Implementation records

Implemented the AST, semantic, compiler, artifact, and specification foundation
described above. The first AST check attempt failed during integration and was
not rerun after the structural-hash and selector changes. No tests or build
checks were run after the final edits; verification remains `UNVERIFIED`.

See [walkthrough](./LANG009.C1.P1-walkthrough.md) and
[handoff](./LANG009.C1.P1-handoff.md).
