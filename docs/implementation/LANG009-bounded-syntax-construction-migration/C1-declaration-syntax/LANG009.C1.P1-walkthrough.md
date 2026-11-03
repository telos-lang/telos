# LANG009.C1.P1 walkthrough

## Result

The AST and semantic foundation for the bounded syntax migration is implemented.
Source intent now has direct representations for member side, initializers,
expression bodies, stored properties, header derivations, class-side `Self`,
and labeled tuple-pattern coordinates. The existing construction product model
remains the semantic authority.

## Changes

- Added syntax-owned `MemberSideSyntax`, `InitializerDef`, `StoredPropertyDef`,
  backing modes, derivation requests, expression-position `Self`, expression
  member bodies, setter `value` binding, and labeled tuple-pattern entries.
- Added class/data header derivation parsing, class-side heads, initializer
  parsing, fused and existing-field `via`, tuple/value puns, and nominal record
  construction puns. The parser establishes declaration category before it
  interprets `=`.
- Published stored-property products linking a backing `FieldId` to getter and
  optional setter `CallableId`s. A shared helper forms the backing identity.
- Routed initializer declarations through the existing construction products.
  Primary source initializers use the class-side `call(...)` identity.
- Preserved tuple-pattern coordinates through semantic resolution, coverage,
  static matching, source indexing, and frozen proof products. The canonical
  component index remains an explicit projection for static tuple values.
- Added runtime label lookup for tuple patterns while preserving exact tuple
  arity. Added semantic-world schema V10 and kept the legacy positional wire
  representation readable.
- Updated affected specifications and the core selector-table generator to
  consume direct AST side and initializer products.

The structural-hash audit found coverage for all new AST variants, including
trait property side, member bodies, stored properties, initializers, `Self`
expressions, and labeled tuple-pattern entries. Expression and block bodies
continue to hash as “body present”; member body contents remain outside
declaration-signature hashing.

## Verification

- No tests were added or run.
- The earlier `cargo check -p telos-ast` attempt exited 101 while structural
  hashing and selector integration were incomplete. It was not rerun after
  those edits.
- The compiler/artifact agent reports `git diff --check` passed for its owned
  files. No build result is established.
- Classification: `IMPLEMENTED` + `UNVERIFIED`.

## Deferred

The active source migration is tracked separately in LANG009.C1.P3. Attribute
registry retirement, complete tooling/API presentation, Gate A census, and the
construction-selector cutover remain open.
