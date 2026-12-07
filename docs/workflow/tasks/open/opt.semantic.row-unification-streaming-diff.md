---
ticket_code: T0133
---

# opt.semantic.row-unification-streaming-diff — Reduce proportional temporary allocation in row shape unification

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parent: [opt.compile.inference-and-proof-work](opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/row_solver.rs::unify_shape_with_control`  
Order: after/with opt.semantic.row-solver-transaction-journal; coordinate opt.semantic.row-normalization-and-lacks-index.

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. Sorted zipper already exists; measure actual cloned fields/allocations, not empty Vec construction. Materialize only required extensions. Residual execution/qualification: [opt.semantic.row-streaming-diff](opt.semantic.row-streaming-diff.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified source behavior

After normalizing both rows, `unify_shape_with_control` allocates:

```rust
let mut field_equations = Vec::new();
let mut only_left = Vec::new();
let mut only_right = Vec::new();
```

The merge walk:

- clones unmatched fields into left/right difference vectors;
- clones matching key/type payloads into field equations;
- extends unmatched tail slices;
- may allocate a fresh row variable;
- constructs extension terms from difference vectors;
- returns the full field-equation vector.

This is separate from normalization allocation covered by opt.semantic.row-normalization-and-lacks-index.

## Goal

Keep the canonical sorted merge algorithm, but avoid storing more proportional intermediates than required by the public solver contract.

## Constraint: payload equations

The generic row shape solver intentionally returns payload equalities for the inference coordinator. Those equations may need durable ownership after shape mutation.

Therefore “zero vectors” is not necessarily the correct target.

Distinguish:

- **required output**: field equations consumed after shape solving;
- **temporary differences**: only-left/right storage used to bind tails.

## Stage A — exact counters

Count:

- matched/equation fields;
- only-left elements copied;
- only-right elements copied;
- output equation allocation;
- temporary difference capacity.

Measure real row workloads before choosing more complex APIs.

## Stage B — avoid both difference vectors when one side is empty

The merge can first determine counts/ranges or stream into one scratch buffer.

Potential approaches:

### Two-pass merge
Pass 1 computes:
- equality positions/count;
- left/right difference counts;
- branch shape.

Pass 2 builds only the difference payload actually needed for the selected bind path and equations required by caller.

### Reusable scratch
Solver/coordinator owns reusable difference buffers cleared between calls.

### Iterator-backed extension construction
If `RecordRowTerm::extension` can accept an iterator, build one required difference directly without intermediate Vec.

Choose least invasive.

## Stage C — equation ownership

If caller can consume equations immediately, allow a callback/sink:

```rust
on_field_equation(key, left, right)
```

But do not complicate error atomicity or cross-domain inference coordination merely to remove one required result Vec.

A retained result Vec is acceptable if it is semantically necessary.

## Interaction with opt.semantic.row-solver-transaction-journal

All tail binds/fresh vars occur transactionally. Shape-allocation optimization must not:

- emit equations to an external consumer before transaction success if that would leak failed state;
- reuse scratch whose contents survive rollback incorrectly.

## Tests

- all fields match;
- all fields only left;
- all only right;
- mixed alternating;
- both differences require fresh variable;
- late bind failure;
- 1k-field rows;
- payload equation order unchanged;
- field canonical order unchanged.

## Metrics

- only-left/right copied elements;
- field-equation elements;
- scratch capacity growth;
- fresh vars;
- row unification allocated bytes.

## Closure

Remove avoidable duplicate proportional buffers while preserving exact sorted merge semantics, payload equation ordering, and rollback behavior. Do not claim success by merely moving allocation to another helper.
