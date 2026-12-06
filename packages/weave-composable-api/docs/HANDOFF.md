# Handoff: weave composable API working copy

## Copy status

This package is the isolated replacement candidate for `packages/weave`; the
original package remains untouched for comparison. The candidate now includes
direct and reusable ordinary/result-mapped composition, managed instruments,
checked contracts and test doubles, typed buses, bounded inspection, Pack-based
multimethod registration, and the hardened declaration policies described below.

Package-local closure on 2026-12-06 additionally established these invariants:

- root `retrying` and `memoizing` require either an explicit `matching:` scope
  or `all: true`; broad compatibility helpers remain only in `.layers`;
- memo invalidation/clear advance a bounded attachment generation so a miss
  that was already executing cannot reinsert stale state;
- canonical markers `@circuit_breaker`, `@rate_limit`, and `@handles` coexist
  with legacy declarations while sharing the same runtime engines;
- mutable capabilities use command spelling (`clear()`, `revoke()`, `take()`,
  `flush()`);
- `testkit` is a dev dependency; 152 ordinary cases are compiler-registered
  with `@test`, canonical examples use `@example`, and benchmark operations use
  `@bench`; the production package no longer exports the assertion-specific
  `Expect` adapter or development fixtures/benchmark harness;
- implementation representation types (`MemoKey`, `MemoEntry`, `LatencyStats`,
  `Clause`, `MultimethodCase`, `ArmNode`) are package-internal;
- `scripts/verify.sh` is executable and selects compiler-registered `@test`,
  `@example`, and `@bench` entries through Archon's static catalog; tests use
  conventional `tests/` discovery and no hand-maintained runtime harness.

The focused package and isolated artifact probes are the executable authority.
The W30 migration in this worktree is source-complete but has **not** been
execution-certified after the topology change: prior green `runtime`,
`transformations`, example, or manifest-benchmark results must not be reused as
evidence for the new static catalog. Compiler/runtime prerequisites outside this
package must be reported as blockers rather than worked around here.

## Status

`weave_composable_api.attributes` is source-runtime implemented on the generic ATTR001 declaration-attribute
protocols. The current branch contains focused hardening for lawful cache keys, circuit half-open
probe exclusivity, negative configuration diagnostics, quota-specific errors, rest and bilateral
cache coverage, and updated package status documentation.

This file supersedes the old pre-compile handoff. Do not treat the historical
`UnportableProxyCreation` diagnosis as current; see `probes/README.md` for dated forensic
evidence and rerun probes before assigning ownership.

## Current invariants to preserve

- No `weave` attribute name is special-cased in the compiler or VM.
- `@lru` and `@cached` use application-local hidden receiver state.
- Cache keys use a lawful custom `Eq` backed by egal argument semantics; arbitrary arguments do
  not need `Hash` evidence. This deliberately matches the current keyed-collection runtime, which
  still disambiguates non-numeric hash collisions through `==`. Do not switch to a `KeyEq`-only
  key until collection lookup consumes companion `KeyEq` evidence.
- Generic type arguments participate in cache identity.
- Cached erased values are returned only after `cached is Arm::Result`.
- Errors are inserted into no cache.
- Named setters are rejected by the more-specific `SetterTarget` hook.
- A circuit allows exactly one half-open probe (`HalfOpen -> Probing`).
- `Circuit.state` is observationally pure; cooldown eligibility is reported without claiming the half-open probe.
- `CallLog.calls`, `CallLog.of`, `Tape.takes`, and `Registry.bindings` return detached list snapshots rather than mutable backing collections.
- `RecordingSleeper.pauses` is detached, and `Memoize.stats` is the only public observation surface for cache counters/size; the mutable backing LRU is not exposed.
- `Registry.stats` is the public observation surface for handler/cache counts; the mutable choice cache is not exposed.
- `CircuitBreaker.stats(for:)` and `RateLimiter.stats` are pure immutable observations; reading an unseen per-selector breaker never allocates circuit state.
- `TokenBucket` stores whole tokens plus exact nanosecond fractional credit; refill is capacity-aware and avoids forming an unbounded elapsed×rate intermediate.
- Direct result-transform calls expose only explicit source `S`; the target is attenuated to `S` at the call boundary (`catching<S>(target)`, etc.), avoiding a redundant runtime-inferred target generic.
- `measuring<S>(target)` defaults to `SystemClock.instance`; `measuring<S>(target, clock:)` remains the deterministic overload.
- Direct result transforms compose outside-in without the builder; `ResultSurface<S, F>` is the public spelling for the inner transformed source and preserves that source through stacked transformation.
- Direct result-transform façades are law-tested against the low-level compatibility transform path: both expose the same generated proxy type, so the semantic façade adds no extra proxy layer.
- `Histogram.stats(for:)` returns an immutable `LatencySnapshot`; the mutable `LatencyStats.record` accumulator is internal to the package.
- `MethodIndex` collection queries return detached lists and use standard iterator/filter operations; pack traversal uses refutable `while let` rather than flag-driven loops.
- Recorder mutation hooks (`Tracer.enter/leave/append`, `CallLog.append`, `Tape.append`) are internal; public APIs expose observation/control semantics rather than backing-state mutation.
- Implementation-only cache/dispatch accumulator types are package-internal rather than exported through root or advanced submodules.
- Sleeper implementations and low-level transform handlers/maps are advanced-submodule APIs rather than root exports. Package fixtures and benchmark scaffolding are development-only; Archon measures `@bench` registrations directly. Semantic result maps remain root-visible.
- Generic support helpers (`Attempt`, `Packs`, `Lru`) are support-submodule APIs rather than root exports; `Viewer` remains root-visible as a semantic reflection choice.
- Stateful runtime engines/resources (`Memoize`, `Retry`, `Circuit`/`CircuitBreaker`, `TokenBucket`/`RateLimiter`, `Budget`/`Metered`, `Contracts`) are `.intercept` APIs; root exposes reusable policies and immutable observations.
- Root exposes scoped/explicit semantic layer factories (`tracing`, `timing`, scoped or `all: true` `retrying`/`memoizing`, `circuitBreaking`, `rateLimiting`, `quotaLimiting`, `contracting`, `gating`, `spying`, `stubbing`, `recording`, `rewriting`, `substituting`). Concrete interceptor classes and legacy broad policy helpers live in advanced submodules.
- `weave(target)` is implemented and law-tested as exact identity. No layered `weave` overload exists yet; add them only after the new ordinary `Proxy<S, T, I>` path is compile/runtime-proven.
- Focused package tests consume semantic layer factories rather than demoted concrete layer classes; rewrite and substitute factories both have typed-pack regressions.
- Composition order is law-tested with memoization/quota: `.with(inner).with(outer)` means `outer(inner(target))`; future `weave(target, outer, inner)` must preserve the same nesting while listing outer-first.
- `Multimethod.add` snapshots caller-owned parameter lists, cache capacity is strictly positive, and message dispatch derives exact runtime argument types through the standard iterator pipeline.
- `Multimethod.stats` is the immutable observation surface for registered cases and cache state; scalar counters remain compatibility accessors.
- Contract clause applicability is explicit: erased type mismatch is `None`, not a successful check, and does not increment `Contracts.checked`.
- `ContractPolicy` owns reusable clauses; each `attach` snapshots them into a `Contracts` interceptor with fresh checked/violation counters.
- `QuotaPolicy` creates a fresh `Budget` per attachment and exposes immutable `QuotaStats`; direct `Budget` construction remains the explicit shared-resource path.
- `CircuitPolicy`, `RateLimitPolicy`, `RetryPolicy`, `MemoPolicy`, and `QuotaPolicy` are valid-by-construction reusable configurations; `attach` creates fresh runtime state, and memo rules are copied at the boundary.
- Time-based memo/circuit/rate-limit policies provide production `attach` getters backed by `SystemClock.instance`, plus explicit `attach(clock:)` overloads for deterministic execution.
- Policy construction favors semantic factories (`CircuitPolicy.whole`/`perSelector`, `RetryPolicy.attempts(..., matching:)`, `MemoPolicy.matching`) over raw configuration boilerplate.
- `CallSelection` is the shared all-vs-pattern selector scope for reusable retry/memo policies and contract clauses; policies no longer encode `Option<SelectorPattern>` independently.
- Memo invalidation removes matching bounded-LRU entries immediately and advances one bounded attachment generation; in-flight misses from an older generation cannot reinsert stale values. There is no unbounded selector epoch map.
- `Tracer` reserves sequence slots at call entry, so `records` is already in pre-order and requires no sort; both `Tracer.records` and `Recorder.records` are detached snapshots.
- `RetryExhaustedError` preserves `selector`, `attempts`, and the final downstream `cause`; its `message` remains a compatibility rendering.
- Proxy `Retry` and declaration `@retry` construct the same structured exhaustion error; declaration mediation does not flatten the final cause.
- Retry delay configuration uses `universe.concurrency.Backoff`; the package no longer maintains a parallel schedule type. Production attachment uses `SystemSleeper`/`System.sleep`, while `NoSleeper` remains explicit test/override behavior.
- `WeaveError` policy failures are terminal to `@retry`.
- Circuit breakers distinguish neutral policy rejection from represented downstream failure:
  `DownstreamFailureError` counts toward the circuit, while other `WeaveError` outcomes are neutral.
- `@quota` is the preferred finite call quota; `@metered` remains a compatibility spelling. Both raise `QuotaExceededError`.
- Attribute order is control-flow order: a cache hit skips every mediator below the cache.
- Mutable runtime cache/policy state is never an executable-artifact payload.

## Static closure while runtime optimizer work is in flight

The explicit-source Proxy implementation received a static correctness pass
while unrelated runtime optimizer work was being developed locally. These
changes are committed but remain **uncompiled and unexecuted**:

- `0e6cdccb38` — preserve ordinary structural `S` as the interception source
  type instead of substituting the target's exact runtime type.
- `f6561a672f` — let a rigid generic expected result `S where S |= Protocol`
  select ordinary Proxy `S` before the `T::Surface` default.
- `1e07705f02` — recover the required/routable selector scope from a grounded
  runtime structural surface when a generic wrapper had no ground creation-site
  selector projection.
- `f8d35b4453` — keep the checked creator-view `T <: S` proof at the creation
  boundary rather than re-running it inside the Universe native frame under a
  different viewer.

- `9b02f56903` — require ordinary `rawSynthesize` to receive reified runtime
  source `S`; a missing call-environment binding now fails closed instead of
  silently falling back to the target type.
- `959224f2d3` — retain transforming Proxy source `S` in the runtime generic
  environment and forward it into `rawTransform<S,T,X>`. Transforming
  interception now uses selected source `S`, not target `T`, as its
  source-surface identity; generic structural S uses the same runtime scope
  recovery as ordinary Proxy.
- `f416b02dca` — harden runtime synthesis around that source contract:
  creator authority now comes from the same certified creation-site record as
  the Proxy evidence; handler witnesses require canonical conformance-selection
  provenance (and exact creation additionally matches the compiler-selected
  target); an inaccessible most-derived selector can no longer fall through to
  an accessible parent implementation; generated shape ordering is
  deterministic; method-semantic binding failures fail synthesis instead of
  being ignored; inherited aliases read callable/result metadata from their
  canonical leaf; and transforming result-map normalization preserves unbound
  method generics instead of erasing them to `Dynamic`.

The `proxy_creation` runtime probe now covers both direct
`Proxy<Service>(...)` and a generic contextual wrapper that deliberately calls
`Proxy(of:...)` without spelling `S`; it also checks that a target-only
`hidden()` selector is not exposed.

### Known cross-cutting Proxy gaps — do not misdiagnose as optimizer failures

These are statically visible in the current runtime and require coordinated
runtime changes. Do not paper over them in Weave.

1. **Route-domain and route-arm narrowing are not yet source-surface exact.**
   `VM::proxy_stub_shape` restricts structural Proxy creation by selector, but
   `VM::proxy_type` still clones the selected target method
   signature/callable metadata into the generated stub. Proven interception
   sites now prefer the compiler-recorded `ProvenCallSiteSpec` A/R pair, so a
   live target's extra overload arms no longer widen or narrow `Site` when
   that certified contract is available. The fallback for an unprojectable
   Proven A/R pair still reconstructs Site from runtime route metadata.
   
   The remaining correctness gap is **Arm/domain exactness** for structural S:
   source-arm selection still resolves through T when S has no nominal runtime
   class, so a target-only overload can become `Arm`. Rest entries expose the
   same problem at selector-domain level. Surface rows
   carry canonical `SelectorPattern` domains, while runtime target rest methods
   carry `RestLayout` and `*`/`**`/`***` transport spellings. The current
   VM only uses a same-base heuristic to decide whether a target rest method is
   in an S-derived scope; even a more exact admission test would be insufficient
   if the generated stub then copied the target's broader `RestLayout`.
   
   The correct fix is to synthesize exact selector/rest domains and route
   contracts/arms from grounded `S`, then use `T` only as implementation
   eligibility/forwarding evidence. Selector filtering alone is insufficient.

2. **Generated proxy type identity still contains per-creator/world data.**
   `ProxyTypeKey` currently includes `access_class`, `access_origin`, the
   exact handler witness, and a shape containing target method `ObjRef`s.
   The authoritative Proxy spec requires semantic synthesis-recipe identity and
   explicitly excludes creator authority and process-local DispatchWorld
   identity. Fixing this requires moving creator authority out of type-level
   stub metadata into per-instance state and replacing target-method handles in
   the canonical identity with source-surface/generated-ABI identities. Do not
   simply remove the fields from the cache key: stubs currently read authority
   from `ProxyStubRuntimeSpec`, so that would make class reuse unsound.

3. **Runtime structural membership lacks the captured creator authority form.**
   Interception membership ultimately calls
   `value_satisfies_runtime_surface(..., viewer: Option<&ModuleId>)`, while a
   generated proxy retains `RuntimeAccessOrigin`. Passing `None` can
   under-approximate a creator-visible behavioral surface; inventing a module
   from the native frame would be incorrect. The relation/membership boundary
   needs either an explicit `RuntimeAccessOrigin` entry point or stable creator
   viewer identity carried alongside the proxy. This should be solved together
   with per-instance authority storage.

Until those three seams are addressed and the focused gates are executed,
explicit-`S` Proxy is **source-implemented, not specification-complete**.
Layered `weave(target, ...)` remains gated.

## Focused package gates

The ordinary Proxy callable ABI changed in this continuation, so regenerate
the canonical Universe artifact before trusting package results. From the
repository root:

```sh
packages/weave-composable-api/scripts/probe.sh tools
packages/weave-composable-api/scripts/verify.sh
```

`probe.sh tools` rebuilds the local Archon/Telos binaries and runs
`telos universe ensure --state packages/universe/.telos --output artifacts/universe.telosc`.
Do not commit a stale pre-explicit-S Universe artifact.

The verification script orchestrates the focused Archon package gates, the explicit-source
`proxy_creation --run --strict` discriminator, the direct-transform runtime
probe in strict mode, and `scripts/probe.sh attribute-negative`. Runtime probe
execution errors now fail the script, and `verify.sh` also requires each
probe's explicit `##probe ... pass` marker; a zero exit that prints `FAIL` is
not accepted as verification. Run the benchmark separately when performance numbers, rather
than compile validity, are required:

```sh
archon bench --manifest-path packages/weave-composable-api/Archon.toml --tests --filter bench_cache_attributes
```

The negative gate now requires **both** a non-zero Archon exit and the expected
diagnostic substring for invalid static configuration and illegal targets.
A successful compile cannot satisfy a negative fixture, and an unrelated
compile failure cannot satisfy it merely by being non-zero.

## Important runtime coverage

`tests/cache_attributes_test.telos` currently covers:

- equivalent-call hits;
- positional/labeled/rest and generic-rest argument identity;
- non-`Hash` identity-bearing object arguments;
- structural value arguments;
- proxy `Memoize` parity with the same cache-key law;
- generic instantiation isolation;
- receiver/declaration/overload isolation;
- structural caller-surface convergence;
- inheritance and overrides;
- direct and reflected bilateral operators;
- stateless class-side `@retry` mediation;
- error non-caching;
- `@cached` getter behavior, including capacity-one generic specialization replacement;
- composition order;
- terminal `WeaveError` behavior under retry;
- deterministic half-open circuit success/failure and duplicate-probe rejection;
- deterministic token-bucket refill;
- receiver-local quota/circuit/rate-limit policy state.

## Remaining work

### 1. Release artifact closure

Do not add a `weave`-specific serializer. Once ATTR001.C1.P7 is release-ready, run a differential
matrix for representative `@lru`, `@cached`, `@retry`, and `@circuitBreaker` programs:

```text
source runtime
incremental source rebuild
semantic-artifact downstream compile
executable-artifact fresh load + runtime
```

Compare observable results, reflection metadata, hidden-state invisibility, receiver isolation, and
mediator behavior. A loaded process must start with fresh runtime policy state.

### 2. Generic `@cached` contract

Generic getters are implemented by the current type system, but `GetterTarget<R,T>` does not expose
generic binder count to attribute hooks. `@cached` therefore does not pretend to provide an
unbounded per-specialization table: its capacity-one hidden store keeps one instantiated getter
value per receiver/application at a time. The key still includes fixed generic arguments, so
cross-specialization type confusion is impossible; switching specialization evicts the old one.
If the developer needs several specializations retained concurrently, prefer a deliberately bounded
memoization policy rather than silently changing `@cached` memory growth.

### 3. Target-model gap: subscript setters

Named setters are rejected through `SetterTarget<R,T>`. ATTR001 currently has no equivalent
specialized subscript-setter target view in the public developer API. Until that exists, document
subscript setters as unsupported for `@lru`; do not detect them through selector strings inside
`weave`.

### 4. Class-side stateful policies

ATTR001 supports stateless dynamic mediation on class-side declarations, and `weave` now verifies
`@retry` on a class-side method. Hidden instance-state reservation for class-side methods is
intentionally rejected, so `@lru`, `@cached`, `@quota`/`@metered`, `@circuitBreaker`, and
`@rateLimit` must not claim class-side hidden state without a separate class-side state model.

### 5. Time-domain ergonomics

The current public form remains:

```telos
@circuitBreaker(threshold: 5, cooldownMs: 5000)
```

A future compatibility-reviewed API should prefer `Duration` configuration (for example
`cooldown: 5s`) rather than unit-encoded integer labels. Do not make this a silent breaking
change.

### 6. Naming evolution

`@quota(limit)` is now the preferred finite-quota spelling. `@metered(limit)` remains supported
as a compatibility spelling with identical semantics; do not remove it without an explicit
compatibility/deprecation decision.

### 7. Concurrency

Current state follows ordinary receiver mutation semantics. Do not claim thread safety or
single-flight. If concurrent receiver calls become supported, cache lookup/insert and policy
transitions need explicit synchronization. Never hold a future cache lock across
`invocation.proceed()`.

## House rules for future changes

- Prefer shared state machines used by both proxy and declaration-attribute adapters.
- Keep failure taxonomy explicit: if a weave error semantically represents real downstream failure,
  place it under `DownstreamFailureError`; do not make circuits infer that from message text or policy names.
- Keep static validation in attribute elaboration with `context.reject`.
- Keep runtime collaborators out of privileged static attribute configuration.
- Do not weaken `Hash`/`Eq`/`KeyEq` laws for cache convenience; track the collection runtime's
  eventual companion-`KeyEq` cutover explicitly.
- Do not key declaration-local caches by receiver, selector, caller surface, or `Site`.
- Do not turn benchmark expectations into implementation requirements.
- Update `README.md`, `docs/DESIGN.md`, tests, and probes when public semantics change.
