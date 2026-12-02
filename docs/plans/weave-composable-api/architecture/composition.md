# Functional typed composition

## Canonical interface (design target)

```telos
let resilient = compose(
  circuitBreaking(threshold: 5, cooldown: 10s),
  retrying(attempts: 3, matching: #find(_)),
)
let catalog = resilient(Catalog())
let safe = catching(catalog)
let deferred = deferring(catalog)
let service = weave(Catalog(), tracing(into: tracer), resilient)
```

Each direct operation returns the woven surface immediately; no mandatory builder, .with, .transforming, .build, .wrap or Pipeline type. Stateful instruments have ordinary constructors and expose an instrumented surface and control/observation capabilities.

| Operation | Direct form | Reusable form |
|---|---|---|
| retry | retrying(target, attempts: n) | retrying(attempts: n) |
| circuit | circuitBreaking(target, threshold:, cooldown:) | circuitBreaking(threshold:, cooldown:) |
| rate | rateLimiting(target, rate:, per:, burst:) | rateLimiting(rate:, per:, burst:) |
| quota | quotaLimiting(target, to: n) | quotaLimiting(to: n) or using: budget |
| cache | memoizing(target, capacity:, matching:, ttl:) | memoizing(capacity:, matching:, ttl:) |
| trace | tracing(target, into: tracer) | tracing(into: tracer) |
| observe latency | timing(target, into: histogram) | timing(into: histogram) |
| record | recording(target, into: tape) | recording(into: tape) |
| transform | catching(target), deferring(target), quieting(target), measuring(target) | catching(), deferring(), quieting(), measuring() |
| control | gating(target, with: revoker), revocable(target) | gating(with: revoker); revocable returns grant, not a plain decorator |
| edit | rewriting(target,...), substituting(target,...), guarding(target,...) | corresponding configuration forms where typed |

Additional delegation functions delegating, broadcasting, failingOver construct dynamic or explicitly proven surfaces; do not imply static union surfaces without evidence.

## Type contracts

For a target T with explicit admissible protocol S and proof T satisfies S, an ordinary interceptor returns S. A uniform result transform returns TransformedSurface<S, Same, F> (or canonical equivalent). Do not promise T, infer S from Universe lexical viewer, expose target identity or widen capabilities. Current specs/proxy API must determine how caller-selected S is acquired, reified and forwarded. Read dispatch/interception.md, proxies.md, surfaces.md, transformers.md, authority.md, worlds.md, soundness.md. typed-interception.md is compatibility index only.

Result maps: catching -> Result<R, Error>; deferring -> () -> R (repeatable, escapable continuation; each invocation delivers again, no implicit memoization); quieting -> Option<R> (explicitly swallows raised errors); measuring -> measured value and Duration (decide canonical Measurement<T> vs old tuple with compatibility). timing observes without changing result type. Uniform transformation includes every routable non-reserved arm; do not pretend a runtime selector condition can produce a selective static result type.

## Composition semantics

weave(target, a, b, c) == a(b(c(target))); compose(a,b,c) applied to target means the same. Evaluation of decorator expressions follows normal language argument evaluation, attachment inner-to-outer; entry outer-to-inner; return reverse. Short circuits skip inner policy/body; exceptions and retry/repeated proceed follow existing dispatch laws. Document cache/security order and transformer order (catching(retrying(t)) differs from retrying(catching(t))). Identity and associativity are extensional for pure configuration and equivalent attachment semantics; do not promise proxy identity or identical side effects for arbitrary factory construction.

## Representation gates

The earlier parameterized associated Output<S> sketch is rejected as baseline: associated-types.md §20.2 does not define that form. Use Decorator<S> with ordinary associated Output as the candidate evidence representation; see composition-realization.md. Need compiler evidence for generic conformances and projection normalization. Alternative concrete policy types with typed generic apply, family values or existing callable evidence. Test direct invocation of callable-valued expressions separately. Never erase S or intermediate result type into Any/Dynamic. Compose binary generic adapters first; variadic heterogeneous fold only when canonical Pack and type-map recipes support it. No permanent arbitrary arity series. Direct nesting remains a full supported API if generic composition is blocked. Investigate a general Universe compose only after reusable typed representation established.

## Extension and compatibility

Preserve low-level Intercept<S>, TransformSend<S,FA,FR>, Proxy and explicit capability attenuation for advanced users. Retain legacy Weaver as deprecated adapter only if compatibility needs it; preserve last-added-first behavior and existing result type constraints. Canonical examples never use it. Old stateful interceptor constructors can be advanced attachment handles; avoid making them implicitly reusable policies. Record exact signature, evidence and failure modes in source drafts before coding; no untyped escape hatch or compiler special case.

Detailed source/spec mismatch and realization alternatives: [composition-realization.md](composition-realization.md). Direct ordinary wrappers require a caller-approved S, not the legacy lexical T::Surface shortcut.
