---
id: LANG009.C1.P6
kind: implementation-walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
---

# LANG009.C1.P6 walkthrough — single-line expression bodies

## Outcome

Completed the maintained-source pass that changes clear same-line member
bodies from `{ expression }` to `= expression`. Declaration heads and
expressions were preserved. Initializers and statement bodies remain blocks.

The final residual sweep converted 178 `.telos` bodies and 50 declarations in
embedded Rust test sources. It covered Universe sources, package sources,
examples and benchmarks, semantic golden fixtures, core language fixtures,
and core integration sources. Earlier P6 edits were already present in the
shared worktree and are not included in that residual-sweep count.

Review found that `Ref.letters` had lost its string values in the inherited
diff. The original `A` through `Z` values were restored while keeping the
expression-body form.

## Migration rule

The one-line shape was used to find candidates, then each declaration was
checked before editing. Only flat single expressions changed. Bodies with
explicit `return`, assignments, declarations, throws, control flow, multiple
statements, nested braces, closures, comments, or ambiguous property syntax
remain blocks. Constructor calls and C4 migration-tool inputs were not changed.

The residual source scan found no remaining direct same-line expression-body
candidate in the audited maintained source. Remaining line-shaped matches are
explicit-return bodies, constructor or statement bodies, record/variant
syntax, and C4 migration inputs.

## Verification

- `git diff --check` passed.
- No tests or builds were run, as required by the plan.
- Verification remains `UNVERIFIED`.

## Follow-up

Gate A remains open until its stabilization and verification work completes.
The `.new(...)` call-site and factory-selector migration remains assigned to
LANG009.C2 and must continue to use canonical constructor products to distinguish
construction from ordinary `new` dispatch.
