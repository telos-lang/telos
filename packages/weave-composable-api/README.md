# weave-composable-api

A namespace-adjusted working copy of [`packages/weave`](../weave/README.md).
It keeps the original package available while the composable API is developed
under the `weave_composable_api` namespace.

## Direct result transformations

Both functions require an explicit source protocol `S` and a static target type
`T` proven to satisfy it. They return a generated `TransformedSurface`, not an
instance of the target's nominal type or the original source surface. Selectors
and argument types are preserved; each routable result is mapped uniformly.

| Function | Result mapping | Delivery |
|---|---|---|
| `catching<S, T>(target)` | `R` becomes `Result<R, Error>` | Calls the target immediately. Success becomes `Result::Ok`; raised errors become `Result::Error`. |
| `deferring<S, T>(target)` | `R` becomes `() -> R` | Captures call arguments. Each thunk invocation starts a fresh target delivery; target errors are raised when the thunk runs. |

```telos
from weave_composable_api import catching, deferring
from weave_composable_api.fixtures import Accounts

let accounts = Accounts()
let safe = catching<Accounts::Surface, Accounts>(accounts)
let deferred = deferring<Accounts::Surface, Accounts>(accounts)

let result = safe.withdraw("alice", amount: 25)
let balanceLater = deferred.balance("alice")
let balance = balanceLater.call()
```

`S` is explicit so proxy creation uses the caller-approved source surface.
The result type is `TransformedSurface<S, Same, Attempted>` for `catching`
and `TransformedSurface<S, Same, Deferred>` for `deferring`.

## Remaining package content

The copy also includes the source package's attributes, interceptors, reflection,
dispatch, testing utilities, fixtures, and benchmarks. The original package
README describes those inherited APIs; its verification claims do not apply to
this namespace-adjusted copy.

**Verification status:** This package copy has not yet been compiled or run.
Its direct wrappers and examples remain unverified.
