---
id: LANG009.C1.P2
kind: implementation-handoff
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P2 handoff

## State to inherit

P2 is complete as `IMPLEMENTED / UNVERIFIED`. Do not restore any declaration
side or construction inference from `@class`, `@constructor`, or `@construct`.
The parser's exact-spelling migration diagnostics are intentional. Other
attributes, including `@data`, remain active.

`MemberSideSyntax` is the source authority for dispatch side. `InitializerDef`
and `ConstructorInitializationProduct` carry construction intent. Existing
`.new(...)` construction spelling and compatibility products remain assigned
to Gate B; a user-authored `new` selector is ordinary behavior.

## Evidence and limits

- AST builtin enum tables omit the three retired variants.
- Compiler attribute registry omits their expanders.
- The lowering test oracle uses syntax-side classification without a legacy
  attribute fallback.
- Semantic fixture migration uses the new source model where those fixtures
  previously tested retired authority.
- No tests or builds were run. A scoped `git diff --check` passed, but does not
  establish behavior.

The shared tree was already heavily modified. The AST/parser/compiler files
also contain P1 and P3 work; do not attribute their entire diff to P2 or
revert unrelated hunks. The source corpus census is not complete, and P2 did
not migrate Rust test strings or fixture files outside its focused ownership.

## Next action

Continue with `LANG009.C1.P4`: audit user-facing semantic/LSP/API presentation
for class-side declarations, establish the exact maintained-source census,
and record whether a formatter exists in the live tree. Keep the Gate A/Gate B
boundary already recorded in `CHECKPOINT.md`. Do not start C2 until C1's
attribute authority, presentation, and census work is coherent.
