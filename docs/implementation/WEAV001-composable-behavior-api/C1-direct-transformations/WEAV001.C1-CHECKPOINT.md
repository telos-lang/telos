---
id: WEAV001.C1
category: WEAV
program: WEAV001
checkpoint: WEAV001.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# WEAV001.C1 — Direct result transformations

## Objective and ownership boundary

Establish an isolated, coexisting copy of the `weave` package and add the first
direct operations that transform typed result surfaces. This checkpoint owns
the package copy, its namespace, public exports and documentation for
`catching` and `deferring`.

It does not change `packages/weave`, add language-specific hooks, redesign
Universe proxy semantics, or certify the wider package API.

## Plans ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [`WEAV001.C1.P1`](WEAV001.C1.P1-direct-result-transformations.md) | Isolated package copy and direct `catching` / `deferring` functions | IN_PROGRESS | PARTIAL | UNVERIFIED | Source and TelosDoc authored; no verification run |

## Established constraints

- Use the accepted explicit source protocol `S`; require the target type `T` to
  satisfy `S` and expose the mapped protocol surface.
- Keep result transformation uniform across routable entries by using
  `Proxy.transforming`, `TransformSend` and `TransformedSurface`.
- `catching` maps a delivery result to `Result<R, Error>`.
- `deferring` returns a repeatable `() -> R` that starts a fresh delivery on
  each invocation.
- Keep the intermediate and result types typed; do not erase them through
  `Any` or `Dynamic`.

These are design constraints from the accepted dispatch specifications and the
planning workspace. Runtime behavior has not been verified in the package
copy.

## Stable interface and file map

- Package: `packages/weave-composable-api/`, namespace `weave_composable_api`.
- Public operations: `weave_composable_api.catching<S, T>(target)` and
  `weave_composable_api.deferring<S, T>(target)`.
- Implementation and TelosDoc: `packages/weave-composable-api/src/transform.telos`.
- Root exposure: `packages/weave-composable-api/src/.telos`.
- Source design and task inventory: `docs/workflow/plans/packages/weave/`.

## Verification ledger

No compiler, runtime, test, example, benchmark or formatting command was run
for this copy. Verification is deferred at the user's direction. The wrappers
and their public imports remain unverified.

## Deferred work and risks

- Focused type and runtime evidence for `catching`, `deferring`, mapped routes,
  and repeatable delivery is outstanding.
- The existing transformer implementation and generic evidence path were not
  changed or checked in this slice.
- Package-wide namespace migration and compatibility remain unverified.
- Other dirty Rust source and semantic-test files in the worktree are unrelated
  to this checkpoint and have not been modified here.

## Consultation and amendment ledger

No consultation or plan amendment occurred.

## Active plan and next action

`WEAV001.C1.P1` is active. Continue the direct transformation source slice in
the copied package. Before claiming acceptance, acquire the focused type and
runtime evidence described in the plan and the linked W11 cases. The original
package remains unchanged.
