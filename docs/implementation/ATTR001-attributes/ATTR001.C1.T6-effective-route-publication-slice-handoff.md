# ATTR001.C1 T6 effective-route publication slice handoff

## State

This bounded slice is implemented and focused-tested. ATTR001.C1 remains
`IN_PROGRESS / PARTIAL / UNVERIFIED`.

## Inherited invariants

- Effective-route composition failures are diagnostics, not silently ignored
  results.
- Removing a declaration surface removes effective-route products owned by that
  receiver.
- Do not convert an `EffectiveRouteSet` to `DeclaredRouteSet` merely to reuse
  existing lowering. That would lose inherited `parent_rank` and violate
  descendant-local publication semantics.

## Continuation

The shared route publication now reaches semantic dispatch, lowering, and
runtime installation. Get the current verification and remaining P3 work
from the T6 continuation section of [CHECKPOINT.md](CHECKPOINT.md).

The declaration-surface query owns the effective route product. Use the
recorded parent binding for inherited typed arms. Ordinary aliases resolve
from the immediate parent and retain the source method as their delegate.
The runtime relocates class-wide chain metadata with the same path used for
member-level chains.

Preserve the executable artifact guard until P7 can validate and restore
the pending chain recipes. The standalone Attribute Lab exercises source
execution. Its packaged build reaches the guard without the HTTP dependency
graph.

## Verification

```text
RUSTFLAGS='' cargo check -p telos-semantic                         PASS
RUSTFLAGS='' cargo test -p telos-semantic --lib \
  dispatch::parent_tests::removing_a_surface_removes_its_effective_route_products \
  -- --nocapture                                                  PASS (1/1)
```

The earlier semantic integration target had fixtures missing
`ExpressionAnalysis::caller_surface`. The current target compiled and passed
the focused declaration-surface query ownership regression.
