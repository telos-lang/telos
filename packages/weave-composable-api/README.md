# weave-composable-api

The replacement candidate for `packages/weave`, developed under a temporary
`weave_composable_api` namespace so the existing package can remain untouched
for comparison. At cutover, this implementation is intended to replace
`packages/weave`; the temporary package and namespace are not a second
long-lived implementation.

## Direct result transformations

The direct transformation layer is already independent of the ordinary
`Proxy(of:via:)` explicit-surface blocker because `Proxy.transforming`
carries its source protocol `S` explicitly.

All four operations require an explicit source protocol `S` and a static target
type `T` proven to satisfy it. They return a generated `ResultSurface<S, F>` (an alias over `TransformedSurface<S, Same, F>`),
not an instance of the target's nominal type or the original source surface.
Selectors and argument types are preserved; each routable result is mapped
uniformly.

| Function | Result mapping | Delivery |
|---|---|---|
| `catching<S>(target)` | `R` → `Result<R, Error>` | Immediate. Success becomes `Result::Ok`; raised errors become `Result::Error`. |
| `quieting<S>(target)` | `R` → `Option<R>` | Immediate. Success becomes `Some`; raised errors become `None`. |
| `measuring<S>(target)` / `measuring<S>(target, clock:)` | `R` → `(value: R, elapsed: Duration)` | Immediate. Defaults to `SystemClock.instance`; explicit clock supports deterministic measurement. Errors still propagate. |
| `deferring<S>(target)` | `R` → `() -> R` | Deferred. Arguments are captured; each thunk invocation starts a fresh target delivery. |

```telos
from universe.time.clock import SystemClock
from weave_composable_api import catching(_), deferring(_), measuring(_), measuring(_, clock: _), quieting(_)
from weave_composable_api.fixtures import Accounts, Counter

let accounts = Accounts()

let safe = catching<Accounts::Surface>(accounts)
let optional = quieting<Accounts::Surface>(accounts)

let measured = measuring<Accounts::Surface>(
  accounts,
  clock: SystemClock.instance,
)

let deferred = deferring<Accounts::Surface>(accounts)
let balanceLater = deferred.balance("alice")
let balance = balanceLater.call()
```

The four functions share one package-private typed construction kernel. This
keeps the public API semantic—callers choose the operation they want—while the
implementation centralizes the `S`, `T <: S`, `TransformSend`, and
`TransformedSurface` constraints.

The façade is intentionally zero-overhead at the proxy-structure level:
`catching<S>(target)` produces the same generated proxy type as the low-level
`Weave.of(target).transforming<Attempted>(Catching()).build` path; it does not
wrap that proxy in an additional façade object.

They are ordinary composable operations. Nesting is outside-in. For example,
`measuring<S>` followed by `catching<ResultSurface<S, Measured>>` produces
`Result<(value: R, elapsed: Duration), Error>`. `ResultSurface` hides the
identity argument-map plumbing while keeping the outer operation's source
surface explicit; the concrete proxy target type is still inferred.

Callers select only the source protocol `S`; the target type `T` is inferred
from the target argument and then checked against `T <: S`. The implementation
still names both type parameters internally because `Proxy.transforming`
requires both pieces of evidence.

## Behavior-preserving layers

Behavior-preserving operations are now **targetless semantic layer factories**:

| Function | Fresh behavior |
|---|---|
| `tracing(into: tracer)` | call-tree observation into an explicit shared tracer |
| `timing(into: sink)` | latency observation using the system clock |
| `retrying(attempts:)` | fresh retry counters and production sleeping |
| `memoizing(capacity:, matching:)` | fresh bounded cache |
| `circuitBreaking(threshold:, cooldown:)` | fresh per-selector circuits |
| `rateLimiting(capacity:, perSecond:)` | fresh per-selector token buckets |
| `quotaLimiting(calls:)` | fresh finite call budget |
| `contracting(policy)` | fresh contract counters over reusable clauses |
| `gating(with: revoker)` | revocation through an explicit shared control resource |
| `spying(into: log)` | call observation into an explicit shared log |
| `stubbing(with: stubs)` | configured test answers without target delivery |
| `recording(into: tape)` | replayable history into an explicit shared tape |
| `rewriting(matching:, using:)` | typed argument-pack rewrite for matching selectors |
| `substituting(matching:, with:)` | typed argument-pack replacement for matching selectors |

These functions do **not** create a proxy and therefore do not depend on the
ordinary-Proxy explicit-`S` blocker. Today they can be applied through the
compatibility path:

```telos
let service = Weave.of(target)
  .with(retrying(attempts: 3))
  .with(circuitBreaking(threshold: 5, cooldown: Duration.seconds(10)))
  .build
```

The canonical application name is already reserved for the only universally
safe base case:

```telos
let unchanged = weave(target)
```

`weave(target)` is exact identity: it creates no proxy and preserves the
target's nominal type and object identity.

The remaining blocker is every **layered** overload—eventually
`weave(target, retrying(...), circuitBreaking(...))`—because ordinary
behavior-preserving proxy creation must first honor caller-selected source
surface `S`. No `T::Surface` workaround is used here.

### Layer order

The compatibility builder applies layers **inside-out**:

```telos
Weave.of(target)
  .with(inner)
  .with(outer)
  .build
```

is behaviorally `outer(inner(target))`; the last `.with` runs first on
entry. The future direct form intentionally uses the inverse listing
convention:

```telos
weave(target, outer, inner)
```

also means `outer(inner(target))`. Layer factories themselves are
order-neutral values; only application determines nesting. The law suite uses
memoization and quota to prove this distinction, because an outer cache can
skip an inner quota on hits while an outer quota charges every caller entry.

Stateful policy values remain reusable independently of the ordinary-Proxy blocker:
`CircuitPolicy.attach`, `RateLimitPolicy.attach`, `RetryPolicy.attach`,
`MemoPolicy.attach`, `QuotaPolicy.attach`, and `ContractPolicy.attach` create fresh runtime state. Configuration factories keep
intent visible: `CircuitPolicy.whole` / `perSelector`,
`RetryPolicy.attempts(..., matching:)`, `MemoPolicy.matching`, and `QuotaPolicy.calls`. Internally these policies share `CallSelection` for the same all-vs-pattern scope semantics. Memo policies copy and
validate their rule configuration before attachment.
Time-based policy `attach` getters use `SystemClock.instance`; deterministic code can call `attach(clock:)`. The zero-argument retry
attachment uses `SystemSleeper`; tests can inject `RecordingSleeper` or
`NoSleeper` explicitly. Retry delay schedules use the standard
`universe.concurrency.Backoff` rather than a package-local duplicate.

## Root API boundary

The root namespace favors semantic operations, policies, observation snapshots,
and primary utilities. Implementation-only records such as `MemoKey`,
`MemoEntry`, `LatencyStats`, `MultimethodCase`, and `ArmNode` remain
available from their advanced submodules but are no longer promoted from the
package root.

Stateful interceptor engines follow the same rule. The root exports
`MemoPolicy`, `RetryPolicy`, `CircuitPolicy`, `RateLimitPolicy`,
`QuotaPolicy`, `ContractPolicy`, and their observation types; concrete
runtime engines/resources live under `weave_composable_api.intercept`.

Mutable cache internals are not part of the observation API: use
`Memoize.stats` and `Registry.stats`; their backing caches are private.

The same rule applies to execution mechanics: sleeper implementations,
low-level transform handlers/identity maps, and the benchmark harness live in
`weave_composable_api.intercept` or `weave_composable_api.bench` rather than
the root namespace. Concrete behavior interceptors such as `Timing`, `Tracing`, `Rewrite`, `Gate`, `Spy`, `Stubbing`, and `Recording` are likewise advanced-submodule types; root callers use their semantic factories. The root keeps the semantic result maps
(`Attempted`, `Measured`, `Deferred`, `Maybe`) because callers use them
with `ResultSurface`.

Generic support helpers (`Attempt`, `Packs`, `Lru`) likewise live under
`weave_composable_api.support`; only the semantic reflection viewer remains
promoted at the root.

## Remaining package content

The package also includes attributes, interceptors, reflection, dispatch,
testing utilities, fixtures, and benchmarks inherited from the earlier
implementation. Those areas are being migrated toward the composable API in
place under this temporary namespace.

**Verification status:** these direct wrappers have source tests and a focused
`direct_transforms` probe, but this GitHub-side change has not been compiled or
executed locally yet.
