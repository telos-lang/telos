---
id: LANG009.C1.P7
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P1
  - LANG009.C1.P4
  - LANG009.C1.P6
---

# LANG009.C1.P7 — Explicit callable signatures and inferred stored-property heads

## Goal

Implement the user's clarified member grammar: a bare property head with an
initializer declares stored state whose type comes from that initializer;
computed getters and methods state explicit callable result types.

## Authority

The user's clarified rule supersedes the previous P6 assumption that an
unannotated `name = expression` is a computed getter. P6 remains an accurate
record of the edits made then, but its preserved-head conversions must be
reclassified against this grammar before Gate A can close.

At member-declaration position:

```telos
name -> T = expression        // computed getter
name: T = expression          // typed stored property
name = expression             // inferred stored property
mut name: T = expression      // mutable typed stored property
mut name = expression         // mutable inferred stored property
name(_ value: A) -> T = expr  // method with explicit public contract
name=(_ value: T) = expr      // setter
```

The parser establishes category from the declaration head and callable
signature before consuming `=`. Setter lookahead remains a distinct
`=(_...)` production. Stored-property type evidence comes from the initializer
expression and is published only through the canonical `FieldSemanticSignature`.
Later assignments do not create or revise a property's type.

## Scope

- Parser classification for bare inferred properties, typed properties,
  mutable properties, getters, methods, and setters.
- Required `-> ReturnType` on getters and methods, and explicit annotations on
  method parameters, as stated by the user. Index accessors also require typed
  index parameters; index getters require an explicit result type. Top-level
  module functions follow the same public-signature rule: every parameter is
  typed and every function/getter has an explicit result type, including
  bodyless native and intrinsic declarations.
- Canonical initializer-based stored-property type formation, provenance, and
  query invalidation/dependencies.
- Maintained source whose previous bare getter or untyped callable spelling
  changes category or becomes invalid under the new public-signature rule.
- Normative specifications and this checkpoint's durable state.

Do not infer field types from later writes, introduce a second property type
cache, change callable or field identity, or start the Gate B constructor
selector cutover.

## Invariants

- `name = expr` and `Self.name = expr` are stored properties, never getters.
- An implicitly backed property without an explicit type requires a declaration
  initializer; `mut name` with neither type nor initializer is invalid. A
  property exposing existing storage may take its type from that canonical
  backing field.
- A getter is syntactically identified by `-> T`; a method by its parameter
  list plus explicit `-> T`.
- Top-level `fn` declarations are an explicit callable boundary too. Every
  parameter has an authored type, and every function/getter declares `-> T`.
  Local closure inference and the initializer's class-result contract remain
  separate declaration rules.
- Index accessors are callable members: index parameters are typed, and index
  getters state `-> T`; setter value typing follows the setter contract.
- `name=(_...)` remains setter syntax and is distinguished by valid setter
  parameter lookahead.
- Initializer inference consumes formal expression knowledge only. Unknown or
  dynamic expression outcomes remain unknown or dynamic; advisory observations
  never establish the field type.
- Inferred type is owned by the field-signature query/product, with source
  initializer changes participating in its input identity and dependency graph.
- Initializer analysis consumes current canonical field/callable/construction,
  data/enum, associated-family, and dispatch products. Inter-property dependencies are
  condensed into strongly connected components and evaluated dependency-first;
  recursive components remain unknown until Telos defines recursive property
  inference semantics. Query dependencies omit edges within an inferred cycle
  so the query graph remains acyclic; dependency-only analysis retains the
  cycle's external semantic dependencies. When field-signature work exists,
  the source-derived dependency graph is rebuilt to schedule dependents even
  when a previously unknown cycle becomes acyclic.
- Instance and class-side fields retain separate canonical `FieldId`s.
- Existing `StoredPropertyProduct`, backing-field identity, and property
  accessor identities remain the sole semantic authority.

## Work

1. Update parser category recognition and explicit callable-signature parsing.
2. Enforce explicit callable signatures on method, getter, and index getter
   productions while retaining setter syntax. Apply the same typed-parameter
   and explicit-result requirements to top-level module functions.
3. Infer an unannotated stored property's type from its initializer in the
   canonical field-signature query, using existing semantic products and
   recorded dependencies.
4. Migrate or explicitly classify maintained source whose declaration meaning
   changes under the new grammar, including P6 expression-body conversions.
5. Keep the source specifications, decision record, and checkpoint aligned.
6. Reconcile source functions and module-function fixtures with the explicit
   contract while preserving intentional negative parser cases.
7. Review the scoped diff and whitespace. No tests or builds are authorized in
   this pass; verification remains `UNVERIFIED`.

## Acceptance

- All five property spellings in the table form the intended AST categories.
- Inferred properties with established initializer evidence publish that type
  on the canonical field signature; insufficient evidence remains explicitly
  unknown or dynamic.
- Implicit properties with neither type nor initializer are rejected, while
  typed properties may omit an initializer and `via` properties use their
  canonical backing field's type.
- Acyclic inferred-property dependencies resolve independently of source member
  order; cyclic components remain unknown rather than publishing an
  iteration-order-dependent type.
- Getter and method callable contracts require the authored types specified
  above; index getters do as well, and setter behavior remains distinct.
- Module functions and getter-form module functions reject missing parameter
  types or result annotations for Telos, native, and intrinsic declarations.
- Maintained source no longer relies on the old bare-getter interpretation or
  omitted method/getter result types.
- Query dependencies and initializer input changes invalidate the inferred
  field fact without making declaration-surface identity depend on defaults.
- Checkpoint records state implementation and verification separately. No
  behavioral verification is claimed without a later authorized gate.
