---
id: WEAV001.C1.P1
category: WEAV
program: WEAV001
checkpoint: WEAV001.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# WEAV001.C1.P1 — Direct result transformations

## Objective

Begin the Weave composable API in a separate package namespace and provide
direct typed `catching` and `deferring` functions. The accepted design and
full task inventory are maintained in
[`docs/workflow/plans/packages/weave`](../../../workflow/plans/packages/weave/README.md);
this numbered plan owns current execution status.

## Fixed contracts

- Keep `packages/weave` unchanged; develop in `packages/weave-composable-api`
  with package name `weave-composable-api` and namespace
  `weave_composable_api`.
- Each wrapper accepts an explicit protocol `S`, requires `T <: S`, and returns
  the corresponding `TransformedSurface<S, Same, F>`.
- Use existing `Proxy.transforming` and transformer types. Do not add a
  compiler hook or infer `S` from the wrapper module's viewer.
- `catching` represents raised delivery errors as `Result::Error`.
- `deferring` captures call arguments and returns a repeatable thunk that
  delivers the target when invoked.
- Keep TelosDoc self-contained and describe nominal versus generated surface
  identity, error conversion, and deferred delivery.

## Tasks

1. Duplicate the tracked `packages/weave` package into the new package path,
   assign unique package/test/example/benchmark namespaces, and update internal
   imports and script paths.
2. Add `catching` and `deferring` module functions over explicit protocol
   surfaces and publish them from the package root.
3. Document both functions with TelosDoc and update the copied package's
   README and handoff so inherited status is not presented as evidence for the
   copy.
4. After verification is authorized, add focused coverage for error mapping,
   repeatable deferred delivery, and transformed route preservation; acquire
   the corresponding narrow package checks before claiming this plan complete.

## Verification constraint

The user directed that verification not run yet. No check, test, example,
benchmark or formatting command is part of this execution slice. Keep the plan
`IN_PROGRESS / PARTIAL / UNVERIFIED` until a later authorized verification
gate completes.

## Starting state and ownership

- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/const-data`.
- Branch and base revision: `feat/const-data`, `3e4e8a7`.
- `packages/weave` had no scoped modifications at plan start.
- Other Rust source and semantic-test changes in the worktree are outside this
  plan and must be preserved.
- Primary files: `packages/weave-composable-api/Archon.toml`,
  `packages/weave-composable-api/src/.telos`,
  `packages/weave-composable-api/src/transform.telos`, and its README/docs.

## Current result

Tasks 1–3 have source changes. Task 4 is deferred. No behavior or package
verification has been acquired; see the shared checkpoint record for current
status and follow-up.
