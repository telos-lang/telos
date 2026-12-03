# SCO-005 — Replace row-solver whole-state trial clones with checkpoint/rollback journaling

Priority: **P0**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary source: `telos-semantic/src/types/row_solver.rs`  
Depends on: SCO-014. Coordinate with SCO-006.

## Problem

The row solver uses clone-and-commit for transactional operations. A typical unification attempt creates `let mut trial = self.clone()`, mutates the clone, and replaces `self` on success. `solve_many` follows the same safety pattern.

This gives simple atomicity, but the cost of one speculative operation is proportional to total solver state rather than the number of entries changed by the operation.

Structural records/rows are expected to be a significant Telos feature, so this scaling model should be fixed before large row-heavy code becomes common.

## Target design

Implement a reversible mutation journal.

```rust
struct RowCheckpoint {
    journal_len: usize,
    epoch: u32,
}

enum RowUndo {
    Substitution { var: RowVarId, previous: Option<RecordRowTerm> },
    AliasParent { var: RowVarId, previous: RowVarId },
    Rank { var: RowVarId, previous: u32 },
    LacksInsert { var: RowVarId, field: FieldKey },
    // any other mutable row state
}
```

API:

```rust
let cp = solver.checkpoint();
match solver.try_unify_in_place(a, b) {
    Ok(v) => {
        solver.commit(cp);
        Ok(v)
    }
    Err(e) => {
        solver.rollback(cp);
        Err(e)
    }
}
```

## Journal rules

1. Record the old value **before the first mutation** of a location after the active checkpoint.
2. Roll back in reverse order.
3. Nested checkpoints may be supported if useful; if not required, explicitly reject nesting.
4. A successful outer operation discards the relevant journal range.
5. Rollback must also restore version/normalization-cache state introduced by SCO-006.
6. Diagnostic/provenance state that participates in transactional solving must be journaled too.

## Alternative: persistent maps

Do not replace the whole row solver with persistent maps merely to obtain rollback unless measurement shows that is simpler/faster. The current solver is local and mutable; a compact undo log is the expected best fit.

## Aliasing/union-find

If row variables use path compression, path compression itself mutates parent links and therefore must be journaled. Two acceptable approaches:

- journal every parent rewrite;
- avoid path compression while a checkpoint is active and use union-by-rank/size.

Prefer the simpler behavior first; row variable sets are likely small enough that rollback correctness matters more than aggressive compression.

## Failure atomicity

Write tests that snapshot the solver's externally observable state, force a failure after several intermediate mutations, roll back, and assert exact semantic equivalence to the pre-attempt state.

Do not test only a failure that happens before mutation.

## Integration plan

1. Enumerate every mutable row-solver field.
2. Add private mutation helpers for each field.
3. Add journal/checkpoint types.
4. Convert one transactional unification entry point.
5. Add failure-midway regression.
6. Convert `solve_many`.
7. Remove `self.clone()` transactional paths.
8. Add counter `row_full_solver_clones`; assert zero in normal operation.
9. Integrate SCO-006 normalization cache rollback/version semantics.

## Counters

- checkpoints created;
- commits;
- rollbacks;
- undo entries written;
- maximum journal depth;
- full solver clone count;
- mutations per successful/failed solve.

## Acceptance

- no whole `RecordRowSolver` clone is required for ordinary speculative unification/solve-many;
- rollback restores exact pre-attempt state;
- successful semantics and diagnostics match current behavior;
- memory allocated per failed local row unification scales with changed entries, not total solver size;
- cancellation/error paths do not leave a partially mutated solver.

## Non-goals

- changing row type semantics;
- replacing normalization algorithm (SCO-006);
- canonical record-row interner redesign;
- parallel row solving.
