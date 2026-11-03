---
id: LANG009.C1.P4
kind: implementation-handoff
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P4 handoff

## State to inherit

P4 is complete as `IMPLEMENTED / UNVERIFIED`. The shared checkout remains on
`main` at `74d6ff508` with extensive unrelated and LANG009 edits. No reset,
cleanup, staging, or commit was performed.

Current class-side presentation uses `Self.` and class-side subscript syntax
uses `Self[...]`. The existing virtual-source renderer already had this
projection. No source formatter or LSP document-formatting provider exists in
the live tree.

`SelfClass` has a formal class-object value type and an applied lexical
`TypeForm` denotation formed from canonical declaration binders, including
record-row binders. Its source receiver kind is `SelfClassObject`. Editor
resolution uses formal facts first and falls back to the lexical declaration
owner in class mode for incomplete input. Do not infer the mode from the AST or
the spelling `Self`. Static evaluation must not treat it as dynamic `self`.

## Census and residuals

The tracked-source scan excluded `**/archive/**` and `**/archived/**` and found:

- Four matches in four maintained `.telos` files: two direct negative
  diagnostics, one LSP source marker comment, and one explanatory historical
  comment.
- Seven matches in two Rust files: three parser diagnostic strings and four
  legacy input/output strings retained by `telos-ast/src/bin/c4_migrate.rs`.

The C4 fixtures are not current positive language input. Its migration-only
parser accepts the targeted `attr.retired:` diagnostic namespace so it can
process old source; the production parser still reports the retired forms.
Do not remove these fixtures unless replacing the independent C4 migration
coverage.

The two parser-negative fixtures have `.expected` files beginning with
`attr.retired`. No behavioral tests were run, so their runtime/fixture behavior
remains unverified.

## Verification limits

- `git diff --check` passed for the affected paths; this proves whitespace
  hygiene only.
- No tests or builds were run, as required by P4.
- The semantic and receiver-resolution paths received two read-only reviews.
  Neither review ran tests or builds.
- Gate A is not accepted. Do not start C2/Gate B until C1 closes.

## Next action

Do not repeat the corpus migration. When a later stabilization plan authorizes
verification, run the focused parser-diagnostic, C4 migration, and
`SelfClass`/`Self.` completion gates first. Record those results separately
from workspace certification. Keep `.new(...)` call-site migration assigned
to Gate B.
