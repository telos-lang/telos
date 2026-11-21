# Attribute ergonomics demo

Standalone Telos-source examples for the current `feat-attributes` ATTR001 API.

The bundle contains one source module per attribute, with the test cases declared
in the same module as the attribute implementation. `tests/runtime/src/main.telos`
only aggregates those colocated suites into one testkit harness.

Implemented examples:

- `@trace` — generic existing-body transform.
- `@deprecated` — passive metadata plus a runtime deprecation transform.
- `@counted` — hidden attribute-owned per-receiver state.
- `@tracedGetter` — getter-specific implementation transform.
- `@clamped` — mutable-property setter transform.
- `@defaultInt` — pending getter body provision.
- `@route` — typed registration of existing callables.
- `@registeredTest` — typed registration of nullary `Unit` methods.
- `@dynamicTrace` — fixed-shape dynamic declaration interception.

Notes:

- `@deprecated` here does **not** provide compiler use-site warnings; the current
  public ATTR001 source API has no generic usage-advisory protocol yet.
- `@registeredTest` is intentionally not named `@test` because the existing
  `testkit` package already owns a `@test` marker/discovery surface.
- `@dynamicTrace` exercises the currently supported fixed-shape dynamic lane.
  ATTR001.C1.P3 is still closing constrained forwarding, full bilateral evidence,
  rest, class-side, and class-wide dynamic cases.
- Physical `StorageRepresentation<T>` is deliberately not used.
- The manifest assumes this directory is placed adjacent to `packages/testkit`
  (for example `packages/attribute-ergonomics-demo`). Adjust the path dependency
  if you place it elsewhere.
