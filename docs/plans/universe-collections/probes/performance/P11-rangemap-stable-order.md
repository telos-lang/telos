# P11 — RangeMap retained ordering and AVL source cost

- Status: PROPOSED
- Subsystem: existing source RangeMap + C01 stable ordering.
- Hypothesis: migrating persistent RangeMap comparisons to FrozenOrder fixes behavior-world soundness and frozen-dispatch specialization can offset the additional capability layer.

## Correctness

- W1 RangeMap built under one order;
- publish W2 behavior with observably different lawful order;
- old RangeMap lookups/updates remain W1;
- newly constructed RangeMap is W2;
- AVL invariant validator remains green.

## Performance

Compare current ordinary `<=>` source prototype and retained FrozenOrder candidate for:

- insert;
- point lookup;
- overlap/range lookup;
- remove;
- full iteration.

## Decision

Once C01 is ratified, persistent ordered source structures should converge on one stable-order capability rather than RangeMap retaining a special live-dispatch exception.
