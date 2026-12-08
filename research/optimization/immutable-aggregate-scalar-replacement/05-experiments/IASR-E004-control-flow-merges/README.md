# IASR-E004 — control-flow product merges

## Hypothesis

The first useful same-shape product joins can be lowered with compiler-owned destination leaves and predecessor edge transfers in the existing structured bytecode compiler. A new general SSA IR is not required for this slice.

## Discriminators

E004 must distinguish:

1. both predecessors produce the same exact transparent Data shape;
2. nested products;
3. one predecessor produces an exact canonical materialized value and must bridge through logical projections;
4. one predecessor cannot reach the join;
5. same physical leaf shape but different exact Data identity — must not join;
6. represented Data — must remain canonical under the current effect-sensitive representation gate.

## Structural success

For eligible same-shape virtual predecessors:

    branch A -> destination leaves
    branch B -> destination leaves
    join -> direct leaf projection

There should be no branch-local ConstructData solely to cross the join.

## Current baseline

Current LANG005 discovers virtual shapes from constructor-shaped binding initializers. An `if`/match expression producing a product is not itself recognized as a construction shape for the binding, so these are future T0147 cases rather than existing optimization expectations.

## Status

DESIGNED / NOT RUN. Runtime execution waits for a compatible reusable target.
