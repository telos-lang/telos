---
id: LANG009.C1.P4
kind: implementation-walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P4 — Presentation and Gate A census

## Outcome

Completed the remaining Gate A source-presentation review, maintained-source
migration, and lexical `Self` receiver work. Current class-side source
projections use `Self.`; active declarations and ordinary positive examples no
longer use `@class`, `@constructor`, or `@construct`.

The semantic layer now gives expression-position `Self` a declaration-owned
class-object type and an applied `TypeForm` denotation. Source indexing records
it as a class-object receiver. Runtime class-object identity remains
declaration-based.

## Work completed

- Reviewed `ClassPresentation::render_virtual_source` and the relevant API and
  LSP surfaces. The existing projection already writes `Self.foo(...)` and
  `Self[...]`; no renderer or wire-schema change was needed.
- Confirmed that the live tree has no source formatter or LSP document-formatting
  provider. No formatter subsystem was added.
- Migrated the remaining maintained declarations and embedded positive source
  in core fixtures and tests, benchmarks, LSP fixtures, Rust tests, and examples.
  Existing `.new(...)` call sites remain for Gate B.
- Added `declaration_form_with_parameters`, which applies canonical declaration
  binders, including record-row binders. `SelfClass` keeps the declaration's
  `class_object_type` and carries the applied lexical class form as a
  `SemanticDenotation::TypeForm`.
- Added `SourceReceiverKind::SelfClassObject`. Editor resolution uses formal
  facts first and the lexical declaration owner in class mode for incomplete
  input. Advisory analysis supplies only a fallback shape. Static evaluation
  keeps an explicit unsupported result for uppercase `Self`.
- Updated stale explanatory comments to describe `deriving Init`, inherited
  initializer compatibility, and the current class-side syntax.
- Kept four legacy spellings inside the independent C4 mutability migration's
  input/output fixtures. Its migration-only parser accepts `attr.retired:`
  diagnostics so it can process pre-cutover input; the production parser still
  reports those diagnostics.

## Census

The reproducible scan covered tracked `.telos` files, excluding archive and
archived directories:

```sh
git ls-files -z -- '*.telos' ':(exclude)**/archive/**' ':(exclude)**/archived/**' \
  | xargs -0 rg -n '@(class|constructor|construct)\b'
```

The scan covered 1,913 maintained files and found four matches in four files:

- Two negative fixtures directly exercise the retired-attribute diagnostics:
  `telos-core/tests/fixtures/language/compile-errors/ctor_constructor_on_class_rejected.telos`
  and `ctor_construct_on_method_rejected.telos`.
- One LSP fixture uses `/*@class*/` as an in-source marker for the test harness;
  it is a comment, not declaration syntax.
- One explanatory comment in `benchmarks/annotations/showcase.telos` records
  that the retired derive request is now `deriving Init`.

The Rust scan found seven matches in two files:

- Three parser strings provide the targeted migration diagnostics in
  `telos-ast/src/parser.rs`.
- Four source strings are C4 migration-tool inputs and expected outputs in
  `telos-ast/src/bin/c4_migrate.rs`. The supplied brief explicitly excludes
  intentionally retained migration fixtures from the zero-source gate.

No active declaration or ordinary positive language input remains in either
inventory.

## Review and verification

- Two read-only reviews found no architecture issue in the generic form
  construction or the source-index/editor receiver path.
- Representative declaration migrations preserve the prior member and
  initializer roles while expressing them through `Self.` and `init Self`.
- A scoped `git diff --check` passed for the affected AST, core, benchmark, LSP,
  semantic, and migration paths. This is whitespace evidence only.
- No tests or builds were run, as required by the active plan.

P4 is `COMPLETE / IMPLEMENTED / UNVERIFIED`. Gate A remains unaccepted until
its later verification gate supplies behavioral evidence.
