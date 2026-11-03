---
id: LANG009.C1.P5
kind: implementation-handoff
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P5 handoff — initializer generic contracts

## Repository state

- Checkout: `/Users/altunhasanli/telos-lang/telos`
- Branch and revision: `main`, `74d6ff508`
- The shared worktree was heavily modified before this plan resumed. Preserve
  all dirty paths; do not reset, clean, stash, or broadly format.
- No tests or builds were run for P5. Scoped `git diff --check` passed.

## Completed prerequisites

- P1 established the AST/parser and semantic foundation; P3 migrated maintained
  declaration source. Both remain unverified.
- P5 is implemented and unverified. Its walkthrough records the exact changes.
- `LANG009.C1.P2` remains in progress. `LANG009.C1.P4` remains proposed.

## Stable interfaces and invariants

- `InitializerDef` owns its generic binder syntax and `where` clause.
- The canonical factory `CallableId` owns the `GenericSignature` and evidence.
- `ConstructorInitializationProduct` pairs the factory with the hidden
  instance initializer. The hidden signature does not duplicate binders.
- `declaration_signature_id_for_body` selects the factory from the construction
  product. If an initializer body has no product, signature lookup fails closed
  instead of reconstructing identity from selector spelling.
- Callable-body analysis records the owner construction product dependency so
  changes invalidate the paired body.
- Plain `<U>` initializer binders and references have source-index targets;
  LSP generic-kind completion recognizes initializer binders.
- Semantic tests now use `call(...)` factory identity and `init call(...)` for
  source primary initializer body identity. An incremental test asserts the
  body depends on its owner construction product.
- The factory owns generic semantic metadata. Synthesized runtime methods erase
  it under the current runtime model; do not add runtime type descriptors for
  generic binders without a separate specification decision.

## Gate boundary

Source primary initializers and `deriving Init` publish canonical class-side
`call(...)` identities. Gate A leaves old construction call-site spellings and
the remaining `DataPrimary`, `DefaultOnly`, and core `Class.new` compatibility
paths for C2. In particular,
`telos-semantic/tests/semantic/capabilities/generic_conformance.rs` contains
`SkipIterator.new(...)`, and
`telos-semantic/tests/semantic/incremental/generic_contracts.rs` contains
`Box.new(...)`; migrate both with the other semantically resolved construction
calls in C2. Do not rename an ordinary user-defined `new` method.

## Must-read files

- `docs/decisions/accepted/0105-bounded-syntax-and-construction-model.md`
- `docs/implementation/LANG009-bounded-syntax-construction-migration/C1-declaration-syntax/CHECKPOINT.md`
- `docs/implementation/LANG009-bounded-syntax-construction-migration/C1-declaration-syntax/LANG009.C1.P2-attribute-authority-retirement.md`
- `docs/implementation/LANG009-bounded-syntax-construction-migration/C1-declaration-syntax/LANG009.C1.P5-initializer-generic-contract-preservation.md`
- `docs/implementation/LANG009-bounded-syntax-construction-migration/C2-construction-cutover/CHECKPOINT.md`

## Next action and validation

Resume P2, then P4. Keep C2 inactive until C1 closes. Do not run tests/builds
under P2's current verification budget. At an authorized stabilization gate,
inspect the exact test names first, then run the new source-index regression and
focused semantic initializer-generic/constructor-product cases. The current P5
verification state remains `UNVERIFIED`.
