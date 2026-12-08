# Semantic equivalence

IASR equivalence is broader than final returned values.

## Required observables

For every transformed region compare enabled and canonical behavior for:

- returned/assigned values;
- exact product/variant type and specialization where observable;
- equality/hash/=== results;
- source evaluation order;
- exactly-once argument evaluation;
- side-effect order/count;
- exceptions and non-local exits;
- represented StorageRepresentation initialize/read/write calls;
- dynamic dispatch/fallback behavior;
- closure/upvalue lifetime;
- generic/case type/evidence environment behavior;
- reflection/type observations;
- GC reachability.

## Publication law

A new lexical binding cannot be visible in its own initializer.

A mutable rebind cannot become visible until all RHS computations that precede publication have completed.

## Representation effects

Allocation identity for transparent products is not semantic identity, but representation adapters can execute semantic guest code. Eliding backing storage does not authorize dropping those calls.

## Internal failures

Artifact/layout/internal invariant errors are not user-visible semantics to preserve as normal program results, but the optimizer must consume only validated canonical semantic authority and must not create malformed bytecode/layout references.
