---
id: LANG009.C1.P6
kind: implementation-handoff
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P6 handoff — single-line expression bodies

## State

P6 is complete as `IMPLEMENTED / UNVERIFIED`. The final residual sweep changed
178 `.telos` member bodies and 50 declarations inside Rust test-source strings.
Earlier P6 edits were already in the shared worktree and were not recounted.
The shared checkout remains heavily modified at `74d6ff508`; preserve its dirty
state.

## Established rule

Use `header = expression` when a maintained member's complete declaration,
braces, and one flat expression occupy the same line. Keep block bodies for
initializers, statements, explicit returns, nested blocks, closures, and
ambiguous syntax. The final scan found no remaining direct candidate in the
audited maintained source. C4 mutability-migration inputs remain unchanged.

The `Ref.letters` string list was restored after diff review found blank
entries in the inherited change. No other source content was intentionally
changed by this P6 residual pass.

## Verification and next action

`git diff --check` passed. No tests or builds ran, so verification remains
`UNVERIFIED`.

Do not start LANG009.C2 yet. LANG009.C1 remains `IN_PROGRESS` until Gate A
stabilization and verification are complete. The user's preference for
call-based construction belongs in C2: normalize generated primary factories
to class-side `call(...)`, resolve `.new(...)` through canonical constructor
products, migrate confirmed primary construction to `Type(...)` and parent
selection to `super(...)`, and leave ordinary user-defined `new` methods
unchanged. Named initializers keep their names. Remove the core `Class.new`
constructor compatibility path as part of that cutover.
