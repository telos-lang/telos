# IASR-E006 — loop-carried and reassigned products

## Hypothesis

The common mutable lexical product case can use one stable destination leaf region plus staged RHS evaluation. It does not require general memory SSA.

The semantic product remains immutable. Only the binding is rebound to successive values.

## Required discriminators

- zero, one and many loop iterations;
- RHS reads the old product;
- component swap / parallel-copy cycle;
- immutable alias snapshot before reassignment;
- whole-value observation after reassignment;
- branch-local assignment;
- exceptional RHS before publication;
- nested small products;
- represented Data remains excluded until adapter-effect preservation exists.

## Publication invariant

Every RHS leaf must be computed against the old binding environment before any new binding version becomes visible.

A sequential leaf overwrite is invalid whenever later RHS leaves can read earlier destination leaves.

## Status

DESIGNED / NOT RUN.
