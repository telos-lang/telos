---
ticket_code: T0132
---

# opt.semantic.inference-provenance-local-merge — Make inference alias merges local to the merged variables' bound provenance

Priority: **P0/P1**  
State: **OPEN**
Parent: [opt.compile.inference-and-proof-work](opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/checker/inference.rs`  
Coordinates with opt.semantic.inference-worklist-solver and opt.semantic.dense-inference-variable-storage.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Current VarSlot owns bound_origins and bound_roles, and alias union takes and merges only representative-local buckets. Do not redo global-map removal; certify local merge, watcher dedup and diagnostics. Residual execution/qualification: [opt.compile.qualification-baseline](opt.compile.qualification-baseline.md), [opt.compile.final-qualification](opt.compile.final-qualification.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified source behavior

In `InferenceSession::unify_terms` variable unification, the losing `VarSlot` yields its bounds, origins, roles, constraint indices and watchers. The surviving slot merges the local maps and deduplicates roles and watchers. The origin map uses `entry(...).or_insert(...)`. Review the resulting origin choice and diagnostics for the existing deterministic ordering contract.

The older global-map rebuild described in the original proposal has been removed. Remaining work concerns focused parity and scaling evidence for the local merge.

## Goal

Make representative union cost proportional to provenance on the two merged classes.

## Historical ownership proposal

Preferred with opt.semantic.dense-inference-variable-storage:

```rust
struct VarSlot {
    ...
    bound_provenance: BoundProvenanceBucket,
}
```

Possible bucket:

```rust
struct BoundProvenanceBucket {
    origins: HashMap<TypeId, (u32, ConstraintOrigin)>,
    roles: HashMap<TypeId, Vec<InferenceConstraintRole>>,
}
```

Then merge rep1 bucket into rep2 directly.

## Alternative stable-original-variable model

Keep provenance keyed by original InferVarId and resolve representative at lookup time.

Advantages:
- no merge move.

Costs:
- lookup may search multiple class members;
- class membership structure required.

Likely inferior unless diagnostic lookups are rare.

## Small-to-large merge

If buckets can be large and representative choice is semantically flexible, small-to-large merging reduces total movement. But current representative direction may affect other behavior.

Do **not** change representative selection solely for performance in this ticket unless tests establish it is semantically/diagnostically irrelevant.

A local direct merge is already a major improvement.

## De-duplication

Current roles avoid duplicate role entries during rebuild. Preserve that rule.

Origins use `or_insert`, preserving existing target origin when both classes have the same bound. Document which origin wins and preserve deterministic behavior.

## Watcher interaction

`variable_constraint_indices` also merges on alias. opt.semantic.inference-worklist-solver may relocate watchers to VarSlot. Merge:

- watcher lists;
- provenance buckets;
- bounds;
- deferred state;

in one explicit representative-union helper.

## Tests

- one alias merge with unrelated large provenance population -> unrelated entries not visited/moved;
- same bound on both reps preserves deterministic origin;
- role de-duplication;
- repeated chain merges;
- support/proof behavior;
- diagnostic related-constraint output unchanged;
- 1k variables/provenance scaling.

## Metrics

- alias unions;
- provenance entries examined/moved;
- whole provenance map rebuild count;
- watcher entries merged.

## Closure

Variable union must no longer `mem::take` and rebuild all bound origins/roles. Work becomes proportional to the merged representatives' local state.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. VarSlot owns provenance maps and union takes only the losing representative’s local maps. The original global-map rebuild finding is historical. Verify watcher deduplication, diagnostic parity and scaling before qualification.

Source anchors: `telos-semantic/src/checker/inference.rs::unify_terms, bound_origins, bound_roles`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
