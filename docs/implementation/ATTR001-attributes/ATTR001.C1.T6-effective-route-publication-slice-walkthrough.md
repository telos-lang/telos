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
- The semantic integration target remains blocked by six existing
  `ExpressionAnalysis` initializers missing `caller_surface`; those failures
  are outside this slice.

## Deferred

Ordinary dispatch, lowering, runtime inherited publication aliases, and
class-wide interception remain open. The live API still carries
`DeclaredRouteSet` through `CallableSignature.route`; replacing it with a
lossy projection from `EffectiveRouteSet` would discard `parent_rank` and is
not sound.
