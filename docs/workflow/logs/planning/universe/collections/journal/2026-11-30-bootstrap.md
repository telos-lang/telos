# 2026-11-30 — planning bootstrap

## Scope

Create a modular planning workspace for BTreeMap and related essential Universe data structures, emphasizing source-level Telos algorithms plus reusable compiler/VM assistance.

## Repository observations

- Correct worktree confirmed: `~/telos-lang/.worktrees/const-data`.
- Branch at bootstrap: `feat/const-data`.
- HEAD: `2a52ffec1c2d569e4a735f4a3c895e47ae472137`.
- Worktree already contained extensive unrelated changes; none were reset.
- `docs/workflow/plans/` did not exist before this task.
- `RangeMap` is a source-level persistent AVL precedent.
- `Buffer` closely matches mutable B-tree node storage but lacks immutable sealing.
- `Vector` is immutable but exact extent is static.
- current `Ord` + live DispatchWorld semantics expose an ordering-stability problem for stored topology.

## Decisions made

- Telos owns balancing/search/navigation policy.
- VM assistance must be generic storage/mechanical capability.
- begin with conventional B-tree, no persistent leaf links.
- persistent and mutable peers are distinct.
- fanout remains internal.
- BTreeSet shares the same kernel.

## Evidence

- static inventory captured;
- deterministic structural fanout model executed;
- executable Telos probes attempted and blocked by unrelated AssociatedFamily canonical source-index failure.

## Next architectural question

Resolve how `Ord<K>` becomes stable ordered-key evidence across DispatchWorld publication before production tree implementation.
