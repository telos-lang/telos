# Compile-time overhead

IASR must not trade runtime allocation wins for uncontrolled checker/compiler cost.

## Measure separately

For representative functions/packages record:

- ProductPlanner wall time;
- total compile/check time;
- candidate count;
- shape nodes/leaves visited;
- alias/assignment/join edges;
- attribution record count;
- peak compiler memory if available;
- emitted bytecode size/max_slots.

## Complexity target

First-slice planning should stay near O((V + E) * L) with small bounded L and no dense global lattice.

## Diagnostic instrumentation

High-cardinality T0019 attribution must be disabled for normal timing qualification.

Measure:

1. production build without attribution;
2. attribution build for structural evidence;
3. optional compile-time delta caused specifically by attribution.

## Bailout validation

Create stress fixtures with:

- deep nested products;
- >8 leaf roots;
- many predecessor joins;
- many aliases/reassignments.

Verify bounded planner behavior and truthful rejection reasons.
