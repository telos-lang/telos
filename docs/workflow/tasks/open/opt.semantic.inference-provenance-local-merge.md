---
ticket_code: T0132
---

# opt.semantic.inference-provenance-local-merge — Make inference alias merges local to the merged variables' bound provenance

Priority: **P0/P1**  
State: **STRUCTURALLY IMPLEMENTED / release qualification and focused evidence pending**  
Parent: [opt.compile.inference-and-proof-work](opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/checker/inference.rs`  
Coordinates with opt.semantic.inference-worklist-solver and opt.semantic.dense-inference-variable-storage.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Current VarSlot owns bound_origins and bound_roles, and alias union takes and merges only representative-local buckets. Do not redo global-map removal; certify local merge, watcher dedup and diagnostics. Residual execution/qualification: [opt.compile.qualification-baseline](opt.compile.qualification-baseline.md), [opt.compile.final-qualification](opt.compile.final-qualification.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified source behavior

During variable-variable unification, after choosing `rep2` as survivor, current code:

1. moves value substitution/support/proof;
2. appends lower/upper bounds;
3. executes:
   ```rust
   let origins = std::mem::take(&mut self.bound_origins);
   for ((variable, ty), origin) in origins { ... }
   ```
4. does the same for `bound_roles`;
5. merges `variable_constraint_indices`.

Only entries owned by `rep1` need a representative change, but the implementation rebuilds every bound provenance entry in the session.

## Problem

With A alias merges and P total provenance entries, worst-case provenance maintenance can approach O(A × P), even if each merge involves only a small local bucket.

This becomes especially expensive in generic-heavy inference where many variables carry bounds/origins.

## Goal

Make representative union cost proportional to provenance on the two merged classes.

## Recommended ownership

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
