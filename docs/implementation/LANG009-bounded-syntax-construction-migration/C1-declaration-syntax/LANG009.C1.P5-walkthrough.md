---
id: LANG009.C1.P5
kind: implementation-walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P5 walkthrough — initializer generic contract preservation

## Objective and outcome

Preserve initializer-local generic parameters and `where` constraints as
`init Self(...)` replaces legacy constructor declarations. The factory callable
owns the generic contract; its paired instance body consumes that contract
through `ConstructorInitializationProduct`.

The implementation is complete. Verification remains `UNVERIFIED` because the
plan explicitly deferred tests and builds.

## Architecture implemented

- `InitializerDef` retains generic binders and constraints in the AST, and the
  parser accepts them on primary and named initializers.
- Structural hashing and semantic source fingerprints include initializer
  binders and `where` clauses, so edits invalidate the owning products.
- The class-side factory signature forms callable generics through the normal
  signature pipeline. The paired hidden instance signature carries no second
  generic owner.
- Body-to-factory signature selection follows the exact construction product.
  Body analysis validates the factory/body pair and records the owning
  construction product dependency.
- Source indexing records plain initializer binders such as `<U>` and links
  their references. LSP generic-kind completion recognizes initializer binders.
- Compiler projection keeps the factory's semantic generic contract while
  erasing generic metadata from synthesized runtime methods under the current
  runtime model.

## Changed areas

The scoped implementation spans `telos-ast` AST/parser/hash support,
`telos-semantic` signature formation, session pairing, fingerprints, body query
selection, source indexing, and `telos-lsp` completion. The initializer syntax
and generic contract are recorded in TDR-0105 and the class/generic specs.
Checkpoint and plan state now describe the Gate A/Gate B selector boundary.

## Decisions and deviations

`ConstructorInitializationProduct` is the authority that connects the hidden
body identity to the public factory. Selector spelling is not used to pair
them. The source initializer's canonical primary identity remains class-side
`call(...)`; legacy `.new(...)` call-site migration belongs to Gate B. The
generic conformance and incremental-generic fixtures that still invoke
`SkipIterator.new(...)` and `Box.new(...)` are deferred to that migration and
were not treated as verification evidence here.

## Tests and verification

- Added a source-index regression for a plain initializer `<U>` declaration,
  its type reference, and the occurrence-to-binding link.
- Updated semantic identity assertions for source and derived primary
  initializers, and added an assertion that constructor bodies depend on their
  owner construction product.
- Tests and builds executed: none.
- `git diff --check` passed for the scoped changed files.
- Verification classification: `UNVERIFIED`.

## Follow-up

Resume `LANG009.C1.P2`, then `LANG009.C1.P4`. Do not start C2 until C1's
attribute-authority, presentation, and census work is complete. C2 must migrate
the remaining construction call sites and normalize legacy-generated primary
products before claiming construction-selector completion.
