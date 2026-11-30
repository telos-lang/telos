# weave

Typed interception, declaration attributes, reflection mirrors and reflective dispatch for Telos.

`weave` is a library people can use, and a deliberate load test of the language's
reflection, typed dispatch, typed interception and ATTR001 declaration attributes. Every feature
is built on the ratified surface (`docs/work/history/buildwork/ratified/typed-interception.md`,
`typed-dispatch.md`, `reflection.md`, `methods.md`, `families.md`, and `universe.attribute`) and
nothing else: no private hooks, no compiler special cases, no untyped escape hatches.

> **Status (2026-11-22):** `weave.attributes` (`@lru`, `@cached`, `@retry`, `@quota`/`@metered`,
> `@circuitBreaker`, `@rateLimit`) is source-runtime implemented on the generic ATTR001 protocols.
> Executable attribute persistence has materially advanced in ATTR001.C1.P7, but full source /
> incremental / semantic-artifact / executable-artifact equivalence remains part of P7 release
> closure. `probes/README.md` records dated probe evidence rather than release completion.

## What is in it

| Module | Purpose | Language feature it leans on |
|---|---|---|
| `weave.attributes` | Declaration-attached policies: `@lru(capacity)`, `@cached`, `@retry(attempts)`, `@quota(limit)` (preferred; `@metered` compatibility spelling), `@circuitBreaker(threshold:, cooldownMs:)`, `@rateLimit(capacity:, perSecond:)` | `LayoutDerive`, `DynamicBehavior`, `DeclarationIntercept<R>`, `DeclarationInvocation`, `DynamicLayoutSlot`, `CallableTarget`, `GetterTarget`, reified `Arm::Result` |
| `weave.intercept` | Aspects as typed proxy interceptors: `Timing`, `Tracing`, `Memoize`, `Retry`, `CircuitBreaker`, `RateLimiter`, `Metered`, `Contracts`, `Rewrite`, `Gate`; transformers `Catching`, `Timed`, `Postponing`, `Quieting`; `Weave` stack builder | `Invocation<S, Site, Arm>`, `proceed`, `proceed(with:)`, `forward(to:)`, `message`, `Proxy(of:via:)`, `Proxy.transforming`, `Capability.attenuate`, reified `Arm::Result` |
| `weave.mirror` | `Mirror`, `TypeText`, `MethodIndex`, `SurfaceCompat`, `Conformance`, `Inspector`, `SnapshotDiff` | `TypeDescriptor` (all 16 forms), `surface(viewedFrom:)`, `SurfaceDescriptor`, `MethodTable`, `DynamicMethod`, `isSubtype`, `Behavior` |
| `weave.dispatch` | `Multimethod`, `Registry` (command bus, `@Handles`), `Composite`/`Broadcast`/`Failover` (dNU), `Send` | `Message`, `resolveDynamic`, `DynamicMethod#invoke`, `perform<C>`, `doesNotUnderstand`, typed attributes |
| `weave.testing` | `Spy`, `Stubbing`, `Tape`/`Replay`, and `Expect` (testkit assertion failures over doubles) | `Invocation#message` as a replayable value |
| `weave.fixtures` | Sample banking and shape services shared by weave's tests, benchmarks and examples | n/a |
| `weave.bench` | `Bench` harness with drift detection | n/a |

## Declaration attributes

Attach receiver-local policies directly to class declarations without wrapping instances in a proxy:

```telos
from weave import lru, cached

class Compiler {
  @lru(256)
  parse(_ source: Source) -> SyntaxTree {
    ParserRuntime.parse(source)
  }

  @cached
  targetSchema -> Schema {
    buildSchema()
  }
}
```

Additional declaration policies share the same root import surface:

```telos
from weave import lru, retry, quota, circuitBreaker, rateLimit

class RemoteCatalog {
  @lru(128)
  @retry(3)
  @circuitBreaker(threshold: 5, cooldownMs: 5000)
  fetch(_ id: Int) -> Record {
    client.get(id)
  }

  @rateLimit(capacity: 20, perSecond: 5)
  @quota(1000)
  search(_ query: String) -> List<Record> {
    client.search(query)
  }
}
```

### `@lru` vs `Memoize` (and Attributes vs Proxy Weaving)

| Need | Use | Why |
|---|---|---|
| Bounded per-receiver cache on one declaration | `@lru(capacity)` | Receiver-local hidden slot, shared across caller surfaces, preserves nominal class `R` |
| One-value per-receiver getter cache | `@cached` | Targets `GetterTarget<R, T>`, preserves `foo` vs `foo()` distinction; generic getters retain one instantiated value at a time |
| Multi-selector cache, TTL expiry, manual `invalidate`, hit/miss stats | `Memoize` via `Weave.of(...)` | Explicit proxy with runtime `Clock`, `MemoRule`s, and inspectable `store` |
| Runtime-injected sinks (`Histogram`, `Tracer`, `CallLog`, `Revoker`) | `Weave.of(svc).with(...)` | Privileged attributes require compile-time static configuration (`ATTR-STATIC-CONFIG`) |

`@quota(limit)` is the preferred finite receiver-local call-budget spelling. `@metered(limit)`
remains a compatibility spelling with identical behavior; neither is telemetry. Exhaustion raises
`QuotaExceededError` (a `RateLimitedError` subtype for compatibility).

### Caching semantics and guarantees

- **Canonical spelling:** `@lru(capacity)` takes one positive `Int` capacity (no nullary `@lru` under `TDR-0036`). `@lru(0)` and negative capacities are rejected during attribute elaboration.
- **Receiver-local hidden state:** Each receiver owns its own bounded cache per attribute application. Two instances never share entries; two decorated declarations on the same class never collide; cache storage is invisible to field reflection while `@lru(...)` metadata remains visible to declaration reflection.
- **Key identity:** `@lru` keys on fixed generic type arguments plus the complete selected-arm argument `Pack` using total egal semantics. Immutable values therefore key structurally while identity-bearing object arguments key by object identity. For `Float`, this deliberately follows bitwise egal rather than numeric Map-key SameValueZero: a NaN is equal to itself for cache identity, while `+0.0` and `-0.0` are distinct. Argument values do not need `Hash` evidence; the map may deliberately see hash collisions and resolves them through the cache key's lawful custom `Eq` backed by egal. Caller surface `S` and `Site` do not enter the key, so calls through concrete and structural surfaces share one cache.
- **Successful returns only:** Raised errors unwind before insertion and are never cached; subsequent calls retry the underlying declaration.
- **No implicit cloning:** Cached values are returned with ordinary Telos value/reference semantics. Prefer immutable/value-like results unless shared reference identity is intended.
- **Key stability and purity:** Cache identity uses egal semantics, not arbitrary argument hashing. Immutable/value arguments key structurally; identity-bearing object arguments key by identity. Apply `@lru` only when repeating a call with equivalent receiver state, generic arguments, and arguments is observationally equivalent to returning the cached result.
- **No automatic invalidation:** Mutating fields elsewhere on the receiver does not invalidate cached entries. Include an explicit revision/version parameter in the method signature if results depend on mutable state.
- **Composition order:** Attributes stack top-to-bottom through the frozen declaration mediator cursor (`invocation.proceed()`). A cache hit skips the decorated body and every mediator below `@lru`, while mediators above `@lru` still run.
- **Security/policy ordering:** Because a hit skips lower mediators, any authorization, contract, accounting, or audit policy that must run on every call belongs **above** `@lru`. Putting such a policy below the cache intentionally allows hits to bypass it.
- **Circuit failure classification:** Circuit breakers count ordinary downstream errors plus `DownstreamFailureError` values such as `RetryExhaustedError`. Neutral weave policy rejections such as `QuotaExceededError`, `RateLimitedError`, `CircuitOpenError`, contract rejection, etc. propagate without incrementing the outer circuit's failure count; if one occurs during a half-open probe, that probe is released for another attempt.
- **Concurrency:** Declaration caches and policy state follow Telos's ordinary receiver-mutation execution model; `weave` does not promise thread-safe cache mutation or single-flight. Concurrent equivalent misses may compute more than once in a future concurrent receiver model, but user code must never be executed while holding a future cache lock.
- **Generic getters:** `@cached` remains deliberately bounded to one entry per receiver/application. Its key includes fixed generic arguments, so one specialization can never be returned as another, but selecting a different generic specialization evicts the previous one. If several specializations should coexist, use bounded `@lru(n)` where the declaration shape admits the general callable target rather than making `@cached` unbounded.
- **Target coverage:** `@cached` accepts getters (`GetterTarget<R, T>`); nullary methods (`foo() -> T`) should use `@lru(1)`. `@lru` targets `CallableTarget<R, A, Out>`, but a more-specific `SetterTarget<R, T>` hook rejects named setters because a cache hit would skip mutation. Verified package coverage includes fixed-shape and generic instance methods, positional and generic rest declarations, overloads, structural caller surfaces, inheritance, and both direct and reflected bilateral operator declarations. Subscript setters currently lack a dedicated ATTR001 target view and should not be annotated. `@retry` is stateless and is verified on class-side methods; hidden-state policies (`@lru`, `@cached`, `@quota`/`@metered`, `@circuitBreaker`, `@rateLimit`) remain instance-side because ATTR001 rejects class-side hidden instance state.

## A taste

```telos
from weave import Weave, Timing, Retry, RetryPolicy, NoSleeper, Histogram, Contracts

let histogram = Histogram()
let service = Weave.of(accounts)
  .with(Timing(histogram, clock: clock))                              // innermost
  .with(Retry(RetryPolicy.attempts(3), sleeper: NoSleeper()))
  .with(Contracts())                                                  // outermost: runs first
  .build

service.deposit("alice", amount: 25)      // typed exactly like accounts.deposit
```

An interceptor is an ordinary trait implementation. This is the whole of `Spy`'s shape:

```telos
data Spy(_ log: CallLog)

impl<S> Intercept<S> for Spy {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let outcome = Attempt.run<Arm::Result>(|| { inv.proceed() })
    ...
  }
}
```

The result is `Arm::Result`, so the handler cannot invent a value of the wrong type. When a
handler returns something it did not get from `proceed` (a cached value, a stub), it proves the
type first with a reified test: `if cached is Arm::Result { return cached }`.

## Things worth knowing

- **A proxy is not an instance of its target's class.** It has the target's *surface*
  (INT-RESULT-IS-SURFACE). Types that hold a woven value must be written against a surface
  (`Accounts::Surface`, or a `protocol { ... }`), not the nominal class.
- **Final members are intercepted like any other** (PROXY-FINAL-MEDIATED). Finality limits
  inheritance only; `audit()` in the fixtures reaches every handler.
- **Layers are added inside out.** The last `.with` runs first.
- **Memoize only pure selectors.** `Memoize.everything` is for pure targets; use `MemoRule`
  patterns for the rest.
- **Reflection is viewer-relative.** Every mirror query takes a viewer; the default is the
  weave module, which sees public members.

## Layout

```
Archon.toml
src/        library (attributes, intercept, mirror, dispatch, testing, bench, support)
tests/src/  runtime suites, run by `archon test`
benchmarks/ standalone scripts; see below
examples/   service_stack, cache_attributes
scripts/    measure-memory.sh, probe.sh
docs/DESIGN.md   design, spec-invariant coverage, what Universe must provide, risks
docs/HANDOFF.md  handoff for remaining work
```

## Running

For the focused package gate from the repository root:

```sh
packages/weave/scripts/verify.sh
```

The gate checks the library, runs the runtime suite and cache-attribute example, checks the service
example and cache benchmark target, and asserts all declaration-attribute negative diagnostics.

Individual commands remain available:

```sh
archon test                                              # runtime suites
archon run --example cache_attributes
archon run --example service_stack
archon bench --bench cache_attributes       # @lru/@cached vs direct and Memoize
archon bench --bench intercept_overhead     # layer and aspect cost
archon bench --bench dispatch_paths         # reflective send ladder
archon bench --bench reflection_cost        # descriptor and mirror cost
archon bench --bench memory_churn           # retention and drift
packages/weave/scripts/measure-memory.sh memory_churn   # peak RSS, run from repo root
```

Benchmarks print tab-separated `##bench` records:
`name, iterations, best, median, worst (ns/op), drift (%)`.
