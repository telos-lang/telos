# Policies, attributes and state ownership

## State model

Immutable policy configuration -> application/attachment -> private runtime state -> optional typed observation/control handle. Applying reusable memoizing/retrying/circuitBreaking/rateLimiting twice must create distinct state even for identical target or selector. A supplied Budget, Tracer, Histogram, Tape or Revoker intentionally shares resource identity. Clocks/sleepers are injected collaborators; document ownership and synchronization. No thread safety, single-flight, class-side hidden state or artifact serialization of live state claims.

## Attributes

Canonical @lru(128), @cached, @retry(3), @quota(1000), @circuit_breaker(threshold: 5, cooldown: 5s), @rate_limit(100, per: 1s, burst: 20), @handles. @metered compatibility only; old camelCase and @Handles retained/retired only after metadata and consumers reviewed. Proposed additions @lru(128, ttl: 30s), @retry(3, backoff: 100ms), @requires/@ensures, @timed/@traced, @idempotent are individually gated, not claimed current. Avoid adding marker attributes without meaningful semantics. Static config must be closed; no live runtime collaborator in privileged static hooks. Preserve application-local hidden state, caller-surface polymorphism, const rejection, exact generic identity, declaration order and artifact behavior. Getter-only cached, one generic specialization at a time; setters rejected; subscript setter target gap and class-side state limits stay explicit. Validate positive capacities/attempts/limits as currently specified (Budget(0) deny-all differs from existing attribute quota restrictions). Duration literal syntax/const evaluation verify before replacing cooldownMs.

## Memoization

Require explicit matching rules or explicit all-cacheable-methods opt-in; no silent broad caching and no ambiguous zero-rule convenience. Candidate memoizing(target, capacity: 128, matching: #find(_), ttl: 30s); MemoRule(selector, ttl:) constructor overload, selector literals accepted directly when unambiguous. Selectors, patterns, families, exact methods are distinct. Rules ordered first matching, define duplicate/overlap behavior. Never cache setters/subscript writes or errors; purity and mutable result identity documented. Maintain egal semantics for values/identity objects, generic type arguments and selected arm arguments; preserve NaN/signed-zero and no Hash requirement. Attribute cache keys do not include caller surface/Site or selector/receiver because per-application local. Proxy attachment isolation fixes current key issue; retain exact selector distinction. Coordinate KeyEq cutover; do not change semantics to arbitrary structural hashing.

Hide MemoKey, MemoEntry, backing Lru and mutable epoch map. Expose CacheStats snapshot (size, capacity, hits, misses, evictions, expirations), invalidate(selector), clear(), resetStatistics() with distinct documented semantics. Bound epoch retention or physical eviction; verify TTL boundaries and clock. Preserve explicit legacy inspection only as reviewed advanced adapter.

## Retry and circuit

Retry(3) or retrying(attempts: 3, matching: ..., when: predicate, backoff: ..., sleeper: ...). Policy maxAttempts includes initial delivery. Do not silently retry non-idempotent work; selected operations or explicit broad opt-in, terminal policy errors by default; custom predicate documented. Validate delay, factor, cap, jitter and elapsed-time extensions; actual delay requires real/injected sleeper, recording/no sleeper test variants explicit. Preserve last error as structured cause with selector and attempts. Share retry execution/classification mechanics across declaration and proxy without fabricating Invocation. Circuit tracks Closed/Open/HalfOpen/Probing; exactly one half-open probe in supported execution model; neutral policy rejection releases probe, DownstreamFailureError counts. Queries observational; transition during admission. Scope per attachment vs per selector, no global state by accident. Expose immutable status and cooldown/rejection data; distinguish retry outside/inside circuit.

## Rate and quota

Use typed rate period and burst; define mapping to token bucket, fractional refill, clock monotonicity and overflow. Preserve current rate semantics in compatibility forms. RateLimiter per selector currently; support explicit scope only with tests. Quota is admission not telemetry; rename proxy Metered to Quota (compat adapter). Budget intentionally shareable; zero deny-all and refill validation. Structured RateLimitedError/QuotaExceededError with retry-after when meaningful; preserve compatibility hierarchy until approved.

## Observability and limits

Tracer/Histogram/CallLog instruments constructed directly; timing/tracing/recording functions accept sinks. Define whether timings include retries/cache hits according to layer placement. Expose immutable reports, clear()/reset(), optional limits and redaction for argument/result data. Growth permitted only if recording is intentional and documented. Evaluate bounded per-selector structures and rest-generated selectors. No user code while holding future synchronization lock.

For normative planning details on defaults, cache statistics, transitions and validation, use [interfaces.md](interfaces.md) and [policy-contracts.md](policy-contracts.md).
