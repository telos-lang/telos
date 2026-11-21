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

## Next implementation target

Introduce the shared route-publication product consumed by semantic dispatch,
lowering, and runtime installation. It must retain:

```text
effective descendant rank
exact parent effective-route rank
source CallableId / lexical owner
effective predicates and expected slots
```

Only after that interface exists should `resolve_dispatch_with_trace`,
`project_route_arms`, runtime route heads, and `interceptAll` be migrated.

## Verification

```text
RUSTFLAGS='' cargo check -p telos-semantic                         PASS
RUSTFLAGS='' cargo test -p telos-semantic --lib \
  dispatch::parent_tests::removing_a_surface_removes_its_effective_route_products \
  -- --nocapture                                                  PASS (1/1)
```

The full semantic integration target has unrelated baseline compile errors in
fixtures that omit the newer `ExpressionAnalysis::caller_surface` field.
