---
id: WEAV001
category: WEAV
kind: program
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# Weave composable behavior API

## Objective

Evolve Weave into an idiomatic Telos library for typed behavioral composition,
preserving explicit surface authority and the existing low-level interception
capabilities. The accepted design and detailed task inventory live in the
[composable API planning workspace](../../workflow/plans/packages/weave/README.md).

## Scope

This program owns the `weave` package API, its source layout, exports,
TelosDoc, examples, and package-level implementation evidence. It does not own
language syntax or compiler/runtime hooks. Any required language or Universe
change must follow that subsystem's own implementation program.

Work proceeds in an isolated package copy at
`packages/weave-composable-api`, using the distinct `weave_composable_api`
namespace while the original `packages/weave` remains available.

## Current state

The first direct result-transformation slice is in progress and unverified.
See [program status](WEAV001-STATUS.md) and the
[C1 checkpoint](C1-direct-transformations/WEAV001.C1-CHECKPOINT.md).

## Workflow ticket

[Weave composable API migration](../../workflow/tasks/open/weave.composable-api-migration.md) tracks the package delivery scope and links the local task ledger. WEAV001 retains the implementation checkpoint lifecycle.
