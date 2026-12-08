# IASR-E005 — conditional materialization

## Question

Can a virtual product remain allocation-free on paths that never execute its sole whole-value boundary?

## Mechanism

Current LANG005 allows one whole-value use for transparent products. Materialization is emitted at the consumer, not at construction.

For a whole-value consumer placed in only one branch, the emitted ConstructData should also remain branch-local.

## Discriminators

- false branch: projections only, whole-value branch not executed;
- true branch: one whole-value materialization executes;
- both paths agree with disabled mode;
- branch-local materialization does not create an eager pre-branch object.

## Why this matters

This is the minimum proof of allocation sinking independent of mutable loops or call inlining. It distinguishes source-site construction count from dynamic materialization count.

## Status

DESIGNED / NOT RUN.
