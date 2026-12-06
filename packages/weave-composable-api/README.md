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
| `W.catching<S>(target)` | `R` → `Result<R, Error>` | Immediate. Success becomes `Result::Ok`; raised errors become `Result::Error`. |
| `W.quieting<S>(target)` | `R` → `Option<R>` | Immediate. Success becomes `Some`; raised errors become `None`. |
| `W.measuring<S>(target)` / `W.measuring<S>(target, clock:)` | `R` → `(value: R, elapsed: Duration)` | Immediate. Defaults to `SystemClock.instance`; explicit clock supports deterministic measurement. Errors still propagate. |
| `W.deferring<S>(target)` | `R` → `() -> R` | Deferred. Arguments are captured; each thunk invocation starts a fresh target delivery. |

```telos
import weave_composable_api as W
from universe.time.clock import SystemClock

class Accounts {
  balance(_ id: String) -> Int { 100 }

  withdraw(_ id: String, amount: Int) -> Int {
    if amount > 100 { throw Error("insufficient funds") }
    100 - amount
  }
}

let accounts = Accounts()
let safe = W.catching<Accounts::Surface>(accounts)
let optional = W.quieting<Accounts::Surface>(accounts)

let measured = W.measuring<Accounts::Surface>(
  accounts,
  clock: SystemClock.instance,
)

let deferred = W.deferring<Accounts::Surface>(accounts)
let balanceLater = deferred.balance("alice")
let balance = balanceLater.call()
```

The four functions share the same explicit-source construction discipline. This
keeps the public API semantic—callers choose the operation they want—while the
implementation centralizes the `S`, `TransformSend`, and `TransformedSurface`
constraints after the target is attenuated to the approved source.

The façade is intentionally zero-overhead at the proxy-structure level:
`W.catching<S>(target)` produces the same generated proxy type as the low-level
`Weave.of(target).transforming<Attempted>(Catching()).build` path; it does not
wrap that proxy in an additional façade object.

They are ordinary composable operations. Nesting is outside-in. For example,
`W.measuring<S>` followed by `W.catching<ResultSurface<S, Measured>>` produces
`Result<(value: R, elapsed: Duration), Error>`. `ResultSurface` hides the
identity argument-map plumbing while keeping the outer operation's source
surface explicit.

Callers select only the source protocol `S`. Direct transform parameters are
accepted as `S`, so a nominal target is attenuated at the call boundary before
proxy synthesis. This keeps the approved source visible to both static and
runtime route inference when transformed surfaces are stacked; the public API
does not expose a redundant target generic `T`.

## Behavior-preserving operations and reusable composition

Explicit generic free-function calls use a module alias on this toolchain:

```telos
import weave_composable_api as W
```

Direct functions take a target and an explicitly selected source protocol. Targetless
forms retain reusable configuration, not an already-attached private cache, bucket,
circuit or budget.

```telos
let policy = memoizing(capacity: 64, matching: SelectorPattern.from(#describe(_)))
let first = W.memoizing<Accounts::Surface>(Accounts(), policy)
let second = W.memoizing<Accounts::Surface>(Accounts(), policy)
```

The two applications have independent memoization state. Explicitly supplied
resources such as a tracer, clock, tape, call log or shared `Budget` retain their
identity.

| Operation | Targetless behavior |
|---|---|
| `retrying(attempts:, matching:)` | route-scoped retry configuration |
| `retrying(attempts:, all: true)` | explicit broad retry opt-in |
| `memoizing(capacity:, matching:)` | route-scoped bounded cache configuration |
| `memoizing(capacity:, all: true)` | explicit broad memoization opt-in |
| `circuitBreaking(threshold:, cooldown:)` | circuit configuration |
| `rateLimiting(capacity:, perSecond:)` | token bucket configuration |
| `quotaLimiting(calls:)` | private budget configuration |
| `quotaLimiting(using:)` | intentionally shared budget |
| `contracting(policy)` | reusable contract clauses, snapshotted on attachment |
| `tracing(into:)`, `timing(into:)` | observation into supplied sink |
| `gating(with:)`, `spying(into:)`, `recording(into:)` | supplied resource |
| `stubbing(with:)`, `rewriting(matching:, using:)`, `substituting(matching:, with:)` | configured behavior |
| `catching()`, `quieting()`, `deferring()`, `measuring()` | result-map configuration |

Use `compose(outer, inner)` and `W.weave<S>(target, decorator)` to combine
configurations. The inner layer attaches first and the outer layer receives the
call first. Binary composition is the supported design; arbitrary heterogeneous
variadic composition is not supplied.

```telos
let policy = compose(
  memoizing(capacity: 64, matching: SelectorPattern.from(#describe(_))),
  quotaLimiting(calls: 10),
)
let service = W.weave<Accounts::Surface>(Accounts(), policy)
```

`Decorator<S>` has an associated `Output`; compositions propagate the inner
output as the outer input, rather than erasing it. For example,
`compose(catching(), measuring(clock: clock))` maps each result to
`Result<(value: R, elapsed: Duration), Error>`.

`weave(target)` is exact identity: no proxy is allocated.
The low-level compatibility builder remains available for existing tests and
custom interceptors. It accepts attached interceptors, so policy factories now
need explicit `.attach` when used with it:

```telos
let service = Weave.of(target)
  .with(retrying(attempts: 3, all: true).attach)
  .with(circuitBreaking(threshold: 5, cooldown: Duration.seconds(10)).attach)
  .build
```

Both forms use the same interception engines. The legacy builder's last
`.with` is outermost. In the functional form `compose(outer, inner)` lists
the outer layer first.

### Management and testing instruments

```telos
let cache = Memoization<Accounts::Surface>(on: Accounts(), policy: memoizing(capacity: 64, all: true))
let spy = Spy<Accounts::Surface>(on: Accounts())
let recorder = Recorder<Accounts::Surface>(on: Accounts())
let grant = W.revocable<Accounts::Surface>(Accounts())
```

For the cache constructor, use a `MemoPolicy` (not a composition of policies).
The instruments expose `target` for distribution and separate observation or
control operations: cache statistics and invalidation, spy calls and clearing,
recording and replay, and revocation. `CallRecorder` is the metadata-only
observation sink; `Recorder<S>` is the replay instrument. The low-level spy
interceptor is named `SpyInterceptor`. Replay uses the existing tape semantics
and can repeat side effects; it is not a new typed replay engine.

The verification suite and the `composition` probe are the acceptance gates for
the new generic conformance and cross-artifact composition path. Run the independent
`python3 packages/weave-composable-api/scripts/check/composition_core.py` gate
from the repository root to certify the minimal algebra. See
[the implementation checkpoint](docs/COMPOSABLE-API-IMPLEMENTATION.md) for
verified results, the remaining full-package artifact blocker and deferred work.

### Typed command and event buses; checked test doubles

The second implementation tranche adds `Command`, `CommandBus`, `EventBus`,
`Stub<S>` and `Mock<S>`. Typed command discovery requires explicit command
evidence; events publish to Unit-returning subscribers. Stub registration
accepts a unique monomorphic exact source route, checks typed responses
before attachment use, and rejects unsupported route shapes rather than
guessing. Strict mocks reject excess and unexpected calls before delivery.

See [public instruments implementation](docs/PUBLIC-INSTRUMENTS-IMPLEMENTATION.md)
for full usage, registration contracts, isolated runtime results and the
remaining bus publication blocker.

### Checked contracts, bounded inspection and Pack dispatch

`ContractSet<S>` registers checked exact-route predicates with `forRoute`.
`Inspector.metadata(value)` is passive; `Inspector.activeGetters(depth:, nodes:)`
uses an explicit getter allowlist, redaction and a hard node budget.
`Multimethod<R>.onPack<Pack<...>>` supports arbitrary closed positional
arity through a checked Pack body and a variadic `call` entry point.

See [third-tranche implementation checkpoint](docs/CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md)
for usage, isolated runtime results and the remaining compiler gates.

### Registry lifecycle and runtime-certified instruments

`CommandBus`, `EventBus` and `Registry` support receiver-identity
`unregister(target)` and `clear()`. Independent artifact probes certify
the typed buses, legacy registry, LRU and method index, plus
`Memoization<S>`, `Spy<S>` and `Recorder<S>`.

See [registry and instrument verification](docs/REGISTRY-INSTRUMENTS-VERIFICATION.md)
for the current publication and runtime gates.

## Root API boundary

The root namespace favors semantic operations, policies, observation snapshots,
and primary utilities. Representation records such as `MemoKey`, `MemoEntry`,
`LatencyStats`, `MultimethodCase`, `ArmNode`, and erased contract `Clause` are
package-internal; they are not exported even from the advanced submodules.

Stateful interceptor engines follow the same rule. The root exports
`MemoPolicy`, `RetryPolicy`, `CircuitPolicy`, `RateLimitPolicy`,
`QuotaPolicy`, `ContractPolicy`, and their observation types; concrete
runtime engines live under `weave_composable_api.intercept`.

Mutable cache internals are not part of the observation API: use
`Memoize.stats` and `Registry.stats`; their backing caches are private.

The same rule applies to execution mechanics: sleeper implementations and
low-level transform handlers/identity maps live under advanced implementation
modules rather than the root namespace. Benchmarking and package fixtures are
development-only: the package registers benchmarks with testkit `@bench` and
keeps synthetic fixture domains under its test world instead of publishing
either as production API. Concrete behavior interceptors such as `Timing`,
`Tracing`, `Rewrite`, `Gate`, `SpyInterceptor`, `Stubbing`, and
`Recording` are likewise advanced-submodule types; root callers use their
semantic factories. The root keeps the semantic result maps
(`Attempted`, `Measured`, `Deferred`, `Maybe`) because callers use them
with `ResultSurface`.

Generic support helpers (`Attempt`, `Packs`, `Lru`) likewise live under
`weave_composable_api.support`; only the semantic reflection viewer remains
promoted at the root.

## Compatibility and verification

Canonical declaration markers use lower snake case: `@circuit_breaker`,
`@rate_limit`, and `@handles`. The older `@circuitBreaker`, `@rateLimit`, and
`@Handles` declarations remain during migration and intentionally retain their
own reflection identity while sharing the same runtime engines. Do not apply a
legacy and canonical spelling to the same declaration.

Mutating Weave capabilities are commands: use `clear()`, `revoke()`, `take()`
and `flush()`. Production library code has no `testkit` dependency; `testkit`
is a dev dependency used by statically registered tests, executable examples,
benchmarks, and test-only expectation helpers.

The development world is convention-driven: top-level files under `tests/`
are inferred targets, shared fixtures live under the non-root `tests/support/`
directory, and declarations opt into the static catalog with `@test`,
`@example`, or `@bench`. Stress cases additionally carry `@tag(#stress)`, and
historically slow cases carry declaration-local `@timeout(...)` policy.

```sh
target/debug/archon test --manifest-path packages/weave-composable-api/Archon.toml --kind test
target/debug/archon test --manifest-path packages/weave-composable-api/Archon.toml --kind example
target/debug/archon test --manifest-path packages/weave-composable-api/Archon.toml --kind test --tag stress
target/debug/archon bench --manifest-path packages/weave-composable-api/Archon.toml --tests
```

The focused package gate is executable directly from the repository root:

```sh
packages/weave-composable-api/scripts/probe.sh tools
packages/weave-composable-api/scripts/verify.sh
```

The verifier runs isolated artifact probes, package checks, statically
registered `@test` cases, `@example` registrations, `@bench` registrations,
explicit Proxy/transform probes, and positive and negative attribute diagnostics.
Archon owns static registration identity and benchmark measurement; performance
comparisons and the cross-mode ATTR001 release matrix remain separate release
evidence rather than being inferred from compile validity.
