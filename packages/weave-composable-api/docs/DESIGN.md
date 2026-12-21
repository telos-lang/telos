# weave-composable-api: design

> This document began as the architecture of `packages/weave` and now tracks
> its replacement candidate under the temporary `weave_composable_api` namespace.
> Historical test, probe and benchmark results from the original package remain
> context only; they are not verification evidence for this candidate. The direct transformation API is tracked in
> [`docs/workflow/plans/packages/weave`](../../../docs/workflow/plans/packages/weave/README.md).
> The copy and its direct transformations remain unverified.

## Purpose

1. A useful library: aspects, reflection tools, a command bus, test doubles.
2. A **correctness test** of Telos reflection, typed dispatch and typed interception: each
   feature is used the way a real library uses it, and several independent paths are made to
   agree (VM subtype relation vs a Telos-side oracle; `is` vs surface conformance; typed send
   vs Dynamic send vs exact invocation; record vs replay).
3. A **stress test**: deep stacks, proxy churn, descriptor churn, cache churn, repeated
   whole-surface reflection.
4. A **performance and memory benchmark** with a layered cost ladder, so a regression in any one
   mechanism shows up as one row.

The original `packages/weave` package has source-runtime evidence, including
declaration-attribute focused tests and examples. Those results do not establish
behavior for `weave-composable-api`. This copy remains unverified; executable-artifact
equivalence for the original implementation is still owned by ATTR001.C1.P7 release closure.

## Design rules

- **Only ratified surface.** Interceptors are ordinary trait implementations. The library never
  builds an `Invocation`, never touches a proxy's target, never uses a private primitive.
- **Typed first, erased once.** Where a heterogeneous collection forces erasure (a list of
  contract clauses, a tape of calls, a registry of handlers) the value is erased at
  registration into `Any` or a closure and **re-typed with a reified `is` test** at use. This is
  the only way an `Arm::Result` or `Arm::Arguments` is ever produced besides `proceed`
  (INT-PARAMETRIC), and it is a deliberate exercise of reified generics.
- **Bounded memory by construction.** Every cache is an `Lru` or a flushed trie; nothing grows
  with traffic except structures whose growth is their purpose (`Tracer`, `CallLog`, `Tape`),
  and each of those has `clear`.
- **Viewer is explicit.** Reflection queries name a viewer (REFL-VIEWER); the default is the
  library's own module.
- **Failure is data inside handlers.** `Attempt.run<Arm::Result>` captures an error while
  preserving the reified result type, so a handler can observe failure and re-raise it
  unchanged.
- **Mediator order is authority.** A declaration mediator that returns without `proceed()`
  intentionally skips every inner mediator and the declaration body. Security-, audit-, and
  accounting-critical policies therefore belong outside caches when they must run on hits.
- **No accidental concurrency promise.** Receiver-local cache/policy state follows Telos's
  ordinary mutable receiver execution model. The library does not claim single-flight or
  cross-thread synchronization; any future synchronization must not hold a lock across
  arbitrary user `proceed()` execution.

## Architecture

```
weave_composable_api
├── support     Attempt, Packs, Viewer, Lru
├── attributes  lru, cached, retry, quota/metered, circuit_breaker, rate_limit
├── intercept   record, timing, histogram, tracing, memoize, retry, breaker, limiter,
│               contracts, rewrite, transform, gate, weaver
├── transform    catching, quieting, measuring, deferring
├── mirror      type_text, mirror, method_index, surface_compat, conformance, snapshot
├── dispatch    multimethod, registry, delegation, reflective
├── testing     doubles, tape, expect (depends on testkit)
├── fixtures    domain (sample services for tests, benchmarks, examples)
└── bench       bench
```

Observation boundary: public history/binding list getters return detached snapshots; querying a state machine does not claim or advance its control state. Memoization exposes immutable `MemoStats` for inspection and does not expose its backing LRU. Registry dispatch follows the same boundary through immutable `RegistryStats`; its mutable choice cache remains private. Circuit and rate-limit monitoring likewise use immutable snapshots; selector state is created only by control/admission paths. Token-bucket refill uses exact nanosecond credit with capacity-aware multiplication, avoiding scaled-capacity storage and oversized elapsed×rate intermediates. Histogram observations are point-in-time `LatencySnapshot` values rather than references to live accumulators. Contract erasure preserves applicability separately from pass/fail, so metrics never count type-mismatched clauses as successful checks. Stateful policy configuration is reusable and valid by construction, while attachment creates fresh mutable state (`CircuitPolicy.attach`, `RateLimitPolicy.attach`, `RetryPolicy.attach`, `MemoPolicy.attach`, `QuotaPolicy.attach`, `ContractPolicy.attach`). Selector scope is represented once by `CallSelection` and reused by retry, memoization, and contract clauses. Memo policies additionally snapshot mutable rule input before attachment. Selector invalidation physically removes matching LRU keys, avoiding both stale retained entries and an unbounded generation map. Tracing stores completed calls in sequence-indexed slots reserved at entry, making ordered record reads O(n) rather than rebuilding pre-order with insertion sort. Retry exhaustion retains the final `Error` structurally rather than reducing causal information to a string. Proxy and declaration-attached retry paths share this error contract. Production retry attachment uses the reactor-backed `System.sleep(Duration).await`. Delay scheduling is delegated to the canonical `universe.concurrency.Backoff`, including its validation and saturating exponential calculation.

Example convention: configure stateful behavior as reusable policies, then call `attach` exactly where runtime ownership is established. This keeps sharing deliberate rather than accidental. Composition order is explicit: compatibility `.with(inner).with(outer)` and future `weave(target, outer, inner)` both denote `outer(inner(target))`. The zero-layer law is already executable: `weave(target) === target`. Public layer factories are thin semantic constructors over those attachment operations; they do not create proxies. Production attachment selects the system clock by default; test code injects a clock explicitly. Read-only reflection queries use detached collection results and the standard iteration pipeline instead of exposing backing lists or rebuilding filtered lists imperatively. Multimethod registration likewise takes ownership through a detached parameter snapshot, while message dispatch maps exact runtime argument types declaratively. `Mirror` and replay queries follow the same rule; recorder internals keep mutation package-internal.

Dependency direction: `support` ← everything; `attributes` depends on `support`, `errors`, and
leaf state machines (`Budget`, `Circuit`, `TokenBucket`) from `intercept`; `mirror` ← `dispatch`;
`intercept` and `mirror` are independent of each other except that tests combine them.

## Declaration attributes (`weave_composable_api.attributes`)

Declaration attributes provide receiver-local policies directly on class members without proxy
indirection or compiler special cases:

```text
declaration
    ↓
LayoutDerive          (validates static config via context.reject; reserves hidden slot)
    ↓
hidden receiver slot  (application-local DynamicLayoutSlot<R, State>, invisible to reflection)
    ↓
DynamicBehavior       (binds slot handle into frozen DeclarationIntercept<R> mediator)
    ↓
frozen declaration mediator chain
    ↓
hit  → prove `cached is Arm::Result` → return
miss → invocation.proceed() → store on normal return → return
```

### Why `DeclarationIntercept<R>` instead of `Intercept<S>`

`@lru` and `@cached` are **not** implemented through `Intercept<S>`. An attributed declaration on
receiver `R` can be reached through multiple valid caller surfaces (the concrete class `R`, a
superclass, a `trait`, or a structural `protocol`). `DeclarationIntercept<R>` is surface-polymorphic
over `(S, Site, Arm)`, allowing every caller surface selecting that declaration to converge on the
same receiver-local cache. Neither `S` nor `Site` enters the cache key, and selector text is
unnecessary because cache ownership already belongs to one attribute application.

### Two-layer boundary (`ATTR-STATIC-CONFIG`)

Privileged attributes require closed compile-time configuration (`ATTR-STATIC-CONFIG`). Policies
configured purely by static parameters (`@lru`, `@cached`, `@retry`, `@quota`/`@metered`,
`@circuitBreaker`, `@rateLimit`) live in `weave_composable_api.attributes`. Policies requiring live runtime
collaborators (`Timing(histogram, clock:)`, `Tracing(tracer)`, `Memoize` with custom rules/TTL/
invalidation/stats, `Contracts`, `Gate`, `Spy`, `Stubbing`, `Tape`) remain on `weave_composable_api.intercept`
and `Weave`.

### Caching invariants (`WEAVE-CACHE-*`)

The test and probe paths in this table are copied regression coverage. Their
presence does not mean they have passed against `weave-composable-api`.

| Invariant | Enforced by | Copied coverage (not run for this package copy) |
|---|---|---|
| `WEAVE-CACHE-RECEIVER`, `WEAVE-CACHE-DECL`, `WEAVE-CACHE-HIDDEN` | `LayoutDerive` application-local `#cache` slot + `DynamicLayoutSlot` | `cache_attributes_test` (receiver isolation, multi-declaration, overload, reflection) |
| `WEAVE-CACHE-TYPED` | `if cached is Arm::Result { return cached }` + `cache.remove(key)` fail-closed | `lru.telos`, `cached.telos` |
| `WEAVE-CACHED-ONE-SPECIALIZATION` | `@cached` uses a capacity-one receiver-local store keyed by fixed generic arguments; changing a generic getter specialization evicts the previous specialization instead of growing without bound | `cache_attributes_test` generic getter specialization regression |
| `WEAVE-CACHE-GENERICS`, `WEAVE-CACHE-ARGS`, `HASH-AGREE` | `lruCallKey(typeArguments, arguments)` hashes only generic type evidence and uses a lawful custom `Eq` backed by egal argument Packs; arbitrary argument values need no `Hash` evidence. Numeric cache identity is egal, not Map SameValueZero. | `cache_attributes_test` (generic instantiations, positional/labeled/rest Packs, structural values, identity objects, NaN/signed-zero behavior, proxy Memoize parity) |
| `WEAVE-CACHE-NO-SURFACE`, `WEAVE-CACHE-NO-SELECTOR` | `DeclarationIntercept<R>`, key omits `S`, `Site`, selector | `cache_attributes_test` (structural surface convergence, inheritance, direct/reflected bilateral mediation) |
| `WEAVE-CACHE-BILATERAL` | Cache ownership remains the selected declaration's receiver-local slot after bilateral orientation selection | `cache_attributes_test` (direct `+(_)` and reflected `+(from:)` each miss once then hit) |
| `WEAVE-CACHE-GENERIC-REST` | Receiver-specialized generic rest Packs remain part of the selected arm's exact cache identity | `cache_attributes_test` (`GenericRestFixture<Int>` and `GenericRestFixture<String>`) |
| `WEAVE-RETRY-CLASS-SIDE` | Stateless declaration mediation may run on class-side methods without reserving hidden instance state | `cache_attributes_test` (class-side transient failure succeeds on the second frozen-cursor attempt) |
| `WEAVE-CACHE-SUCCESS`, `WEAVE-CACHE-ERROR` | `cache.put` runs strictly after `invocation.proceed()` | `cache_attributes_test` (error non-caching for `@lru` and `@cached`) |
| `WEAVE-CACHE-BOUNDED`, `WEAVE-CACHE-LRU` | `weave_composable_api.support.Lru<K, Any>` + elaboration-time `context.reject` for `capacity < 1` | `cache_attributes_test` (recency, capacity 1), `probes/lru_*_capacity.telos` |
| `WEAVE-CACHE-NO-SETTER` | Most-specific `LayoutDerive<R, SetterTarget<R,T>>` rejects named setters because hits would suppress mutation | `probes/lru_on_setter.telos`, `scripts/probe.sh attribute-negative` |
| `WEAVE-CACHE-NO-RESELECT`, `WEAVE-CACHE-CURSOR` | Frozen mediator `invocation.proceed()` only | `cache_attributes_test` (`@lru` + `@retry` and `@lru` + `@metered` both orders) |
| `WEAVE-QUOTA-NAMING` | `@quota(limit)` is the preferred finite-call-budget spelling; `@metered(limit)` remains behaviorally identical for compatibility | declaration attribute tests + negative diagnostic gate |
| `WEAVE-RETRY-POLICY-ERROR` | `retryIntercept` propagates every `WeaveError` immediately | `cache_attributes_test` (direct `WeaveError` and outer `@retry` around exhausted inner quota) |
| `WEAVE-CIRCUIT-SINGLE-PROBE` | `Circuit.admit` claims `HalfOpen -> Probing`; additional calls reject until probe completion | `cache_attributes_test` (deterministic `ManualClock` half-open success/failure and duplicate-probe rejection) |
| `WEAVE-CIRCUIT-DOWNSTREAM-ONLY` | Neutral policy `WeaveError` calls `Circuit.ignored`, while `DownstreamFailureError` (currently `RetryExhaustedError`) still calls `failed`; an ignored probing claim returns to `HalfOpen` | declaration + proxy composition tests for quota rejection and retry exhaustion |
| `WEAVE-POLICY-DOMAIN` | Shared `Circuit`, `TokenBucket`, `RateLimiter`, and `Budget` constructors reject invalid domains eagerly, matching declaration-attribute validation | `aspects_test` constructor-domain regression |
| `WEAVE-CACHE-NO-COMPILER-SPECIAL` | Pure Telos library code against `universe.attribute` only | Repository boundary |

## Feature-to-invariant coverage

Each row names the ratified invariant, the library code that depends on it, and
the copied test or benchmark intended to catch a violation. These files have not
been run against this package copy.

| Invariant | Used by | Copied coverage (not run for this package copy) |
|---|---|---|
| INT-NO-ERASURE, INT-SITE-ARM | every interceptor | `interception_test` (narrowed arm, expected vs actual) |
| INT-SELECTOR-EXACT | `Tracing`, `Veto`, `Memoize` | `interception_test` (overloads), `tape_test` |
| INT-PARAMETRIC | `Memoize`, `Stubbing`, `Rewrite`, `Contracts` | `aspects_test`, `tape_test` (wrong-type stub) |
| INT-REIFIED | `Tracing` (`reflect<Arm::Result>`) | `interception_test` |
| INT-MESSAGE-CALLER / MSG-CALLER-TYPED | `Tracing`, `Recording` | `interception_test`, `tape_test` |
| INT-MESSAGE-LAZY / INT-ARGUMENT-VIEW | `LeanTiming` vs `Tracing` | `intercept_overhead` (rows differ by one `message`) |
| INT-PROCEED-REPEATABLE, INT-TARGET-RESELECTS | `Retry`, `Postponing`, `Twice` | `aspects_test`, `transformers_test`, `interception_test` |
| XFORM-UNIFORM, XFORM-NO-REKEY | `Catching`, `Timed`, `Postponing`, `Quieting`; direct `catching<S>`, `measuring<S>`, `deferring<S>`, `quieting<S>` with target attenuated to selected `S`; direct outside-in composition; façade/low-level generated-type identity | `transformers_test`, `direct_transforms` probe |
| INT-STUB-PER-ROUTE | `Weaver` | `capability_test` (rest stays symbolic) |
| INT-RESULT-IS-SURFACE | fixtures `Ledger`/`Teller` | `capability_test`, `compat_test` |
| PROXY-EXACT-GENERATED, PROXY-CLASS-AGREES, REFL-NO-UNWRAP | `Mirror` | `capability_test`, `stress_test` (shared generated type) |
| PROXY-FINAL-MEDIATED | `Accounts.audit` | `interception_test` |
| PROXY-AUTHORITY, attenuation | `Grant.revocable`, `Capability.attenuate` (no wrapper: CAP-CLOSED needs a concrete `P`) | `capability_test` |
| WORLD-PROCEED-LIVE | `Retry`, `Postponing` | `aspects_test` |
| REIFY-EXACT, REFL-TOTAL | `Mirror`, `TypeText`, `Inspector` | `mirror_test`, `stress_test` (200 stable queries) |
| REFL-VIEWER | `Viewer`, every mirror query | `mirror_test`, `compat_test` |
| REFL-REST-DECLARATION, MTH-REST-ONCE | `MethodIndex`, `Mirror` | `mirror_test` |
| MTH-RESOLVE-SAME-KERNEL, DSP-DYNAMIC-GENERIC-INFER | `MethodIndex.resolve`, `Composite` | `mirror_test`, `reflective_test`, `dispatch_test` |
| MTH-EXACT-ENTRY | `Registry`, `Send.exact` | `reflective_test` (base arm on subclass receiver) |
| MTH-TYPED-ATTRIBUTES | `Registry.discover`, `MethodIndex.attributed` | `dispatch_test` |
| MSG-OF-CHECKED, MSG-G-STATE | `Send`, `Inspector`, `Registry` | `reflective_test` |
| DSP-RESULT-EXPECTS, DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends | `reflective_test` |
| DNU-RESULT-TYPED, DNU-GENERIC-FORM | `Composite`, `Broadcast`, `Failover` | `dispatch_test` |
| DSP-OVERRIDE-VARIANCE | `SavingsAccounts.interest`, `SurfaceCompat` | `compat_test` (narrow covered, widen rejected) |
| Subtype relation consistency | `SurfaceCompat.check` vs `.oracle` | `compat_test` (agreement over a lattice) |
| `is` equals surface conformance | `Conformance.agreesWithIs` | `compat_test`, `reflection_cost` |

## Oracle pairs

A passing test of one mechanism proves little. weave makes independent mechanisms answer the
same question:

- **Subtyping:** `TypeDescriptor#isSubtype` (VM) vs `SurfaceCompat.oracle` (parameters
  contravariant, results covariant, computed in Telos from component queries).
- **Protocol membership:** `v is P` vs `Conformance.satisfies(v, surface of P)`.
- **Sending:** direct send, `perform<C>`, `Message#sendTo`, `DynamicMethod#invoke` on a
  `resolveDynamic` result. Same results over randomized inputs.
- **Interception transparency:** a stack of 0..6 pass-through layers must be observationally
  equal to the bare target over random operation scripts, including raised errors.
- **Record/replay:** a recording replayed on a fresh instance never diverges; on a different
  implementation it diverges exactly at the differing selector.
- **Multimethod:** cached choice equals full selection equals the nominal answer.
- **LRU:** the `Lru` class against a reference model over 2000 random operations.

## Benchmarks and what each row isolates

`intercept_overhead`: direct send, then `Noop` handlers at depths 1, 2, 4, 8, 16, 32 (slope is
the per-layer cost), then one layer of each aspect, then a five-layer realistic stack.
`LeanTiming` vs `Timing` prices `Attempt.run` (a closure and an `Option` pair).
`Tracing` vs `LeanTiming` prices `Invocation.message` materialization.

`dispatch_paths`, a ladder where each row adds one capability: direct → `perform<C>` → Dynamic
send → `Message#sendTo` (prebuilt) → `resolveDynamic` → `DynamicMethod#invoke` → `Message.of` +
`sendTo` → `Send.erased` → dNU composite → multimethod (cached, uncached) → registry.

`reflection_cost`: descriptor materialization (`of`, `reflect`, equality), `surface(viewedFrom:)`
on a small and a large class, `lookup`/`resolve`, subtype and `is`, both compatibility paths,
and the mirror tools (`TypeText`, `Mirror`, `MethodIndex`, `Inspector`).

`memory_churn`: nine scenarios, each preceded by a collection and a `##phase` marker. The
harness reports **drift** (last round ÷ first round); bounded scenarios must stay near 100.
`scripts/measure-memory.sh` adds peak RSS because Telos has no heap counter. Retained sizes are
printed as `##retained` and compared with their configured capacities.

Expected shapes, to be checked against the first run rather than assumed:

- per-layer cost is constant in depth (a slope that grows with depth means handler chaining is
  not O(1) per layer);
- `LeanTiming` < `Timing` < `Tracing` ≈ `Spy`;
- rows 4 through 7 of `dispatch_paths` separate "lookup" from "invoke" from "message
  allocation";
- `surface(viewedFrom:)` is cached per published world, so repeated queries are flat; large vs
  small shows the copy cost;
- tracer growth without `clear` is linear, with `clear` flat; everything else is flat.

## What Universe must provide

The original package and this copy import these names. This table reflects the
ATTR001-era surface rather than the pre-implementation 2026-11-13 bootstrap
state. Historical blocker details live in `probes/README.md`; this interface
map is not verification evidence for the package copy.

| Needed | State | Where the copied package depends on it |
|---|---|---|
| `Intercept`, `TransformSend`, `Invocation`, `Transformation`, `CallSite`, `Intercepted`, `MappedArmOf`, `TransformedSurface` | declared in `universe.callable.dispatch`; ordinary and transforming interception use distinct typed capabilities | `intercept`, direct `transform.telos` |
| `Invocation#arguments`, `typeArguments`, `message`, `proceed()`, `proceed(with:)`, `forward(to:)` | implemented typed interception surface; declaration mediation uses the separate cursor-stable `DeclarationInvocation` continuation contract | every interceptor and declaration-mediator test |
| `Proxy<S, T, I>(of:via:)`, `Proxy.transforming<S, T, FA, FR, X>(of:via:)` | ordinary explicit-source Proxy is now implemented in source but remains unverified; transforming creation already carries explicit source `S`. Direct layered behavior-preserving composition remains gated on the focused ordinary-Proxy compile/runtime proof. | `intercept/weaver.telos`, `intercept/gate.telos`, direct `transform.telos` |
| `Capability.attenuate` | declared in `universe.proxy`; called directly, since `P` must be concrete at the call | `tests/capability_test.telos` |
| `T::Surface`, `S::Surface::MapResults<F>`, `P::Surface::Exact`, `protocol` types | spec only (`surfaces.md`) | fixtures, tests, `Weaver`, `Grant`, `transform.telos` |
| `MapResults<S, F>` alias | declared **locally** in `intercept/transform.telos` with the `surfaces.md` equation, so only the intrinsic projection is needed | `intercept/transform.telos` |
| `doesNotUnderstand<TSel, A, R>(_ message: Message<TSel, A, R>) -> R where TSel <: Selector, A <: Pack<***: Any>` | declared in Universe; `Mirror.understands(Selector)` renamed `Mirror.resolves` to avoid `Any.understands(Symbol)` | `dispatch/delegation.telos` overrides |
| `trait Attribute {}` plus privileged ATTR001 protocols | implemented in `universe.attribute`: marker `Attribute`, target views, layout/implementation/dynamic/registration hooks, declaration-specific mediation | `weave_composable_api.attributes`, `dispatch/registry.telos` |
| `Message<TSel, A, R>(for:, with:)`, `decode`, `send(to:)`, `argumentTypes`, `expects` | declared (`universe/message.telos`) | `Send`, `Inspector`, `Registry`, tests |
| `MethodTable`, `DynamicMethod`, `MethodResolution`, `resolveDynamic`, `invoke`, `attributes<T>()` | declared (`universe/reflect`) | `MethodIndex`, `Registry`, `Composite`, `Send` |
| `TypeDescriptor(of:)/reflect/isSubtype/surface(viewedFrom:)` | declared | `Mirror`, `SurfaceCompat`, `TypeText` |
| `Behavior#superclass` | current Universe: `Dynamic`; spec form `Option<Behavior>` | `Mirror.lineage` reads it with `is Behavior`, which works for both |
| `__module__` | context intrinsic | `Viewer.library` |

Proxy interception and declaration mediation are both live package dependencies. Final release
certification still requires source/incremental/semantic-artifact/executable-artifact equivalence,
but the package no longer treats typed interception primitives as unimplemented placeholders.

## Static review, 2026-11-13

A compile was not possible: the Universe artifact build currently fails upstream
(`associated lookup lowering is not implemented until associated semantic resolution lands`,
in `universe:type.dispatch`). The package was instead checked by hand and by scripts against
Universe sources and the ratified specs. Fixed in that pass:

- `Mirror.isSubtype(of: Mirror)` collided with `isSubtype(of: TypeDescriptor)`: one selector,
  `isSubtype(of)`. The mirror form is now `isSubtype(ofMirror:)`.
- `Registry.publish` ordered handlers with an insertion sort that stops at an unrelated
  binding, so a subtype handler could run after its supertype (handlers `Shape`, `Named`,
  `Circle` for a `Circle` event). It now uses a stable minimal-first topological pick.
- `Inspector` read every zero-arity getter, and Telos spells mutators such as `clear`, `revoke`
  and `flush` as getters. Getters whose every route returns `Unit` are now skipped.
  `SnapshotDiff` now also reports fields present only in the later snapshot.
- The `SurfaceCompat` oracle answered `false` for every generic or rest signature, so the
  VM-vs-oracle law would fail on an inherited `echo<T>`. It now admits identical signatures
  there, which is still independent of `isSubtype`.
- `Retry`'s `impl` block read and assigned private fields. That logic moved into class methods
  (`policy`, `pauseAfter`, `noteExhausted`). `ArmNode.clearAll` likewise moved into the class.
- `Substitute` refined a field expression (`self.replacement is Arm::Arguments`); it now binds
  a local first.
- `===` on data values (`SelectorKind`, `Presence`, `Phase`) became `==`. Identity stays only
  where it is meant (cycle detection, proxy identity tests).
- `protocol` and `type` were used as identifiers; renamed.
- `Ledger` is now declared `protocol Ledger { … }` as in `surfaces.md`.
- Package benchmarks use testkit `@bench` registrations. Archon owns warmup,
  measurement, reporting, and stable benchmark identity; no production
  `Bench`/`BenchResult` harness or manifest `[[bench]]` targets are published.
- The memory helper wraps `archon bench --tests --filter ...` with OS RSS accounting.
  Stateful churn fixtures live in the test world rather than production source.
- Unused imports removed everywhere; `interception_test` was missing `Teller`; `Reroute` is
  instantiated at `Accounts::Surface`, the surface `with` requires.
- `laws_test` multimethod counts were verified by simulating the LCG: all three types appear by
  round 4, so `misses == 3` and `hits == 197` hold.

## Remaining integration risks

Status for the original `packages/weave` on 2026-11-22: source-runtime declaration-attribute tests
exercised reified `Arm::Result` checks, hidden slots, generic/rest/bilateral mediation, inheritance,
composition, circuit state, and token-bucket state. These results are historical context and do not
verify the `weave-composable-api` copy. The remaining risks below describe the inherited
implementation's broader proxy, reflection, and release-artifact integration; `probes/README.md`
is the dated probe log.

1. **Artifact equivalence remains a release gate.** Source-runtime success does not prove
   incremental, semantic-artifact, and executable-artifact parity. ATTR001.C1.P7 owns the generic
   closure; both package namespaces should consume that path rather than add package-specific persistence.
2. **Bodyless members in base classes** (`Sleeper.pause`, `Shape.area`) copy `Clock.now`.
3. **Import paths.** Absolute `from weave_composable_api.support import ...` inside the package.
4. **Transform result-map inference in the compatibility `Weaver.transforming` path.** The direct operations avoid this ambiguity by choosing their result map explicitly and routing through the shared typed `transformResults` kernel.
5. **`P::Surface::Surface == P::Surface`** in `Weaver.with`/`Weave.stack`; `surfaces.md` says a
   protocol form's surface is itself, but the checker must normalize it.
6. **Empty pack type and value** (`Pack<>`, `Pack()`), used by `Inspector.read` and a stress test.
7. **Fields read bare inside `impl` blocks of `data`** (`issues`, `outcome`, `pattern`). Universe
   does the same (`MethodTable.count`), so this is likely fine.
8. **`RingNode` stores `self` in its initializer** (`snapshot_test`).
9. **Multiple statics with equal base name** (`TypeText.list`, `Mirror.of`, `Conformance.explain`)
   rely on arity and labels giving distinct selectors; the original package's script pass reported
   no collisions. This namespace copy has not been rechecked.
10. **`Behavior#name` text** may be qualified; `mirror_test` asserts `contains`, not equality.

## Extension points

- New aspects: write `impl<S> Intercept<S> for X`; add a row to `intercept_overhead`.
- New mirror readers: add to `weave_composable_api.mirror`; add an agreement test against an independent path.
- Contract language, `Quota` by caller module (uses `Viewer` and PROXY-AUTHORITY), tracing
  exporters (a `CallSink`), `Multimethod` with labeled arguments through `Message.selector.slots`.
