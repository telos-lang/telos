# P9 — Slot-only variant payload projection

Worktree const-data, feat/const-data. Partial TASK-0454 continuation.

## Production changes

- Case parameter grammar admits FieldIdentifier as a backing slot only in
  algebraic payload declarations, preserving general method parameter syntax.
  Default hidden constructor labels omit the leading underscore; explicit
  labels and positional slots retain their normal meaning.
- Validate that slot-only ordered case components are terminal.
- Use one projection mapping for variant candidate selection and payload
  resolution. Exact, prefix and suffix observations select only visible
  fields and retain canonical VariantFieldId indices for lowerers.
  Whole-family observations bind no payload. Coverage retains the full
  constructor identity and treats unprojected slots as wildcards.
- Exclude hidden fields from constructed structural variant shapes. Raw
  declaration metadata and complete layout identity remain separate.
- Test P8 metadata authority intersection directly in the VM: local caller
  and viewer admitted; foreign caller, foreign viewer and both foreign
  rejected; visible component still admitted.

## Verification and open gates

33/33 data syntax tests passed; two new semantic pattern tests passed.
Native metadata authority intersection passed. The P8 project reflection
fixture now reaches semantic analysis but fails at missing declaration-backed
Option evidence for Behavior.declarationMetadata and unresolved panic.
Retain it as an explicit ignored regression, not a passing integration test.
It remains necessary to verify end-to-end guest descriptor construction.
The existing complete pattern suite and new runtime variant test are
tracked separately.

Nominal product pattern lowering, variant owner logical slot access,
visibility/via grammar, projection completeness across overloaded case
families, diagnostic witness privacy, portable exact-case evidence, nested
Option representation and live Universe source/storage certification remain
open. No PersistentVector promotion. No artifact schema bump.

## Final focused verification

- Data syntax: 33/33.
- Semantic pattern suite: 17/17 (includes both new focused tests).
- Semantic candidate-resolution suite: 22/22.
- Native metadata authority: 1/1.
- Runtime variant projection: 1/1 (125.34s); construction, visible-only
  matching, complete-state exactness, two physical slots, no hidden getter.
- Total: 74 distinct positive tests. Guest metadata fixture remains
  explicitly ignored for the previously observed semantic blocker.
- Task registry and index validate; scoped diff whitespace check passed.
- Coverage witness construction still retains complete field domains;
  public witness/diagnostic projection must be verified separately.
- No commits or staging. No full workspace verification or storage promotion.
