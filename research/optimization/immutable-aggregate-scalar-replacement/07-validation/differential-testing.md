# Differential testing

## Primary comparison

For each focused fixture run the same source with:

- ProductOptimizationMode::Disabled;
- ProductOptimizationMode::Enabled/current candidate.

Compare semantic outputs/errors first.

## Structural comparison

Then compare:

- planner decision/reason;
- emitted ConstructData/BuildStatic*/variant instructions;
- leaf Reserve/Get/Set/Release operations;
- materialization frontier sites;
- runtime construction/allocation counts;
- represented adapter counts;
- call/frame/GC counters where relevant.

## Path-sensitive fixtures

Run all control choices independently. A branch-local materialization site can exist statically while executing zero times.

For loops cover zero/one/many iterations.

For deopt controls cover both pristine sacred fast path and forced fallback.

## Failure paths

Include fixtures where:

- constructor/RHS expression throws;
- represented initialize/read throws;
- branch predecessor exits early;
- mutable RHS fails before commit;
- closure escapes before outer return.

Verify no partial product publication.

## Source-free parity

For facts intended to survive separate compilation, repeat selected fixtures through persisted dependency artifacts once a provenance-safe artifact lane exists.
