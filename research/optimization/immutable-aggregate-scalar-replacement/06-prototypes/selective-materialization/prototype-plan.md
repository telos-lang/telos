# Prototype C — frontier attribution and selective materialization

## Question

Can materialization remain consumer-driven and cacheable without adding a general path-sensitive object-state analysis?

## Prerequisite

Prototype B correctness containment plus T0019-class diagnostic instrumentation.

## First cut

1. distinguish static planner rejection from materialization frontier cause;
2. record whole-value cause at the consumer;
3. correlate emitted IP to runtime ConstructData/Data allocation;
4. validate E005 branch-local one-shot materialization;
5. implement one straight-line two-use cache only if attribution shows repeated same-value rematerialization.

## Cache model

    value/version
      leaves: available
      cache: Absent | Initialized(slot)

Do not add MaybeInitialized runtime state in the first cache cut.

Branch-local cache remains inside the branch. Mixed post-join cache state declines reuse.

## Exclusions

- represented Data;
- generic retained-environment variants;
- mutable captured products;
- loop-lazy cache;
- nested cache reuse during parent reconstruction.

## Success

- E005 false path executes zero materializations;
- true path executes exactly the expected frontier;
- repeated straight-line whole uses materialize once when cache enabled;
- one-shot values do not gain unnecessary cache slots.

## Falsification

Only add path-sensitive cache state if measured repeated materialization remains material and cannot be handled by simple branch-local/value-version caches.
