# ATTR001.C1 T6 effective-route publication slice walkthrough

## Scope

This slice addressed the two safe correctness defects identified by the T6
reaudit: dropped effective-route composition errors and incomplete incremental
invalidation.

## Changes

- `CheckingContext::publish_effective_route` now emits the same route formation
  diagnostics used by local route formation when inherited composition fails.
- `SurfaceDispatchResolver::remove_surface` removes receiver-relative effective
  route products owned by the removed declaration.
- A unit regression covers removal of an effective route when its declaration
  surface is removed.

## Verification

- `RUSTFLAGS='' cargo check -p telos-semantic` — passed.
- `RUSTFLAGS='' cargo test -p telos-semantic --lib dispatch::parent_tests::removing_a_surface_removes_its_effective_route_products -- --nocapture` — 1 passed.
- The semantic integration target initially had six `ExpressionAnalysis`
  initializers missing `caller_surface`. After the fixture updates, the current
  target compiled and passed the declaration-surface ownership regression.

## Source-runtime continuation

The cold Universe build exposed a compiler-image boundary. Import
recertifies local declared route arms, while class lowering looked only for
effective routes. Lowering now uses those declared arms when no effective
publication is available.

Dynamic hook specialization also needed the interception method's lexical
generic constraints to close its requirement view. Its method-bound
associated projections stay symbolic until invocation. Exact operation
evidence still goes through the closed normalization path.

The inherited regression then exposed two publication gaps. Declaration
surface queries dropped their effective routes before lowering. Inherited
rest aliases also kept unrelocated type handles. Publishing the route
product and relocating alias chains let the regression execute across
direct, typed, and rest sends.

## Deferred

Source-free attribute chain capture and materialization are P7 work. Import
does not reconstitute missing inherited effective-route products. Generic
forwarding through inherited class-wide chains remains an open P3 case.
