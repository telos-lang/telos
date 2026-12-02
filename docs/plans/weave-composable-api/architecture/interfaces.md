# Canonical public interfaces — detailed design contract

This is the candidate API inventory for implementation. Signatures below are design contracts; actual Telos spelling and export selectors are subject to compilation and the authoritative owners. Prefer module-owned fn declarations, not utility classes. Direct wrappers are primary; reusable configurations are overloads, not obligatory intermediates.

## Composition and surfaces

Use S for the caller-approved protocol, T for a nominal or structural target proven T <: S. For surface-preserving operations return S; for mapped operations return M(S,F) = TransformedSurface<S,Same,F>. Never return T as if a generated proxy were nominal. Explicit S is the baseline; inferred S must follow proxy inference at the external creating call site, not the wrapper module's viewer. See composition-realization.md.

| Canonical operation | Required inputs | Additional options | Result |
|---|---|---|---|
| retrying | target, attempts: Int | matching, when, backoff, sleeper | S |
| circuitBreaking | target, threshold: Int, cooldown: Duration | scope, matching, clock | S |
| rateLimiting | target, rate: Int, per: Duration | burst, scope, matching, clock | S |
| quotaLimiting | target, to: Int OR using: Budget | matching | S |
| memoizing | target, capacity: Int, matching: selector/pattern OR rules: sequence | ttl, clock | S |
| memoizing | target, capacity: Int, all: explicit broad opt-in | ttl, clock | S |
| tracing | target, into: Tracer | matching, capture policy | S |
| timing | target, into: Histogram | matching, clock | S |
| recording | target, into: Tape | matching, capture policy | S |
| guarding | target, with: Contracts | applicability mode | S |
| rewriting | target, matching: SelectorPattern, edit: typed pack callable | exact route evidence | S |
| substituting | target, matching: SelectorPattern, replacement | exact route evidence | S |
| gating | target, with: Revoker | none | S |
| revocable | target | none | RevocableGrant<S> |
| catching | target | none | M(S,Attempted) |
| quieting | target | none | M(S,Maybe) |
| deferring | target | none | M(S,Deferred) |
| measuring | target | clock | M(S,Measured) |
| weave | target, decorators in outer-first order | explicit S if needed | composed mapped surface |
| compose | decorators in outer-first order | none | reusable typed configuration |

For each applicable direct decorator provide target-independent overload with same configuration, fresh attachment on each application. No targetless revocable overload unless separate grant-producing composition semantics are specified. Observing (generic callback) is optional extension; recording is replay tape, tracing is metadata telemetry, timing observes elapsed, measuring changes results. Do not expose synonymous quotaLimiting/limiting or timing/measuring for same semantics.

Default configurations:
- Clock defaults to SystemClock.instance at attachment. Explicit clock remains injectable.
- Memo capacity required positive; match required, unless explicit all opt-in. No TTL means no expiration. Empty rule list is rejected rather than silently inactive. First matching rule wins; duplicates reported when detectable.
- Retry attempts counts total delivery attempts; default immediate. Default failure predicate excludes WeaveError; selected matching required OR explicit all-calls opt-in. Positive backoff requires functioning sleeper; no silent no-op. Retry(3) is a configuration value, not authorization to retry all methods of a service. When used as an explicit low-level interceptor, existing behavior is documented.
- Rate per positive duration; rate and burst positive. Default burst = rate, default scope per selector (preserve legacy). Circuit default scope per selector for convenient wrapper; whole explicit. Quota per attachment unless supplied Budget. Budget(0) deny-all; existing attribute quota minimum remains 1 pending compatibility decision.
- TTL positive; zero TTL rejected rather than a misleading permanent cache. Cooldown nonnegative, zero permits immediate next half-open admission.
- Measurement result select existing Universe Measurement<T> if proof supports it; keep legacy Timed/Measured tuple adapter if changing shape. Do not silently change field elapsed to duration in existing API.

## Public constructors and queries

| Type | Canonical construction | Observable/control API |
|---|---|---|
| Spy<S> | Spy(on: target), optionally Spy(target) | target: S; calls snapshot; count(selector), called(selector), calls(of: selector), lastCall: Option<Observed>; clear() |
| Stub<S> | Stub(on: target) | target: S; when(reference).returns/answers/raises; partial forwarding explicit |
| Mock<S> | Mock(on: target) | target: S; strict unexpected calls; verify(), expectations; target-free deferred |
| Recorder<S> | Recorder(on: target) | target: S; tape snapshot/handle; clear(); report via tape.replay(on:) |
| CallRecorder | CallRecorder() | metadata-only CallSink; records, count, failures, countFor(), clear() |
| Tracer / Histogram | Tracer(), Histogram() | immutable snapshots and clear/reset; explicit clock when applicable |
| Budget | Budget(calls) | remaining, spent; take(), refill(calls) |
| Revoker | Revoker() | isRevoked, denied; revoke() irreversible |
| RevocableGrant<S> | revocable(target) | target: S, revoker: Revoker; legacy proxy getter adapter |
| Mirror | Mirror(value[, viewer:]) | reflect<T>(viewer:), viewedFrom(), name, entries, resolves/responds |
| Inspector | Inspector(depth:) | explicit metadata/active mode; skipping, allowlist, redact, node limit |
| Registry | Registry([viewer:]) | bind/discover, find/resolve, dispatch<C,R>, publish, immutable bindings/statistics |
| CommandBus | CommandBus([viewer:]) | discover, bind typed handlers; dispatch<C> -> C::Result where proven |
| EventBus | EventBus([viewer:]) | discover, publish; explicit failure behavior |
| Multimethod<R> | Multimethod<R>(name[, capacity:, viewer:]) | on(typed callable), call(***args), stats, flush() |
| Contracts | Contracts() | requires/ensures with strict exact evidence or explicitly permissive family rules |

Use real Telos constructor overloads where supported. If generic S cannot infer from target, explicit type arguments are legal fallback. Do not add a factory purely to hide inference failure; record compiler gap. Do not claim both constructor spellings if they create conflicting selectors.

## Managed attachment access

Plain decorator returns only S, intentionally no backdoor into policy state. For inspection/control use meaningful stateful instrument or explicit attachment function returning product (target:S, control: narrow capability, stats: observation capability). Candidate memoizingControlled(target, ...) is optional advanced API; prefer Memoize(on: target, ...) instrument if generic constructor evidence permits. Pick ONE canonical form at C2 after probe; do not duplicate public surfaces gratuitously. Explicit sink handles allow observation without requiring raw cache or target exposure.

## Error and absence vocabulary

find returns optional absence but may raise ambiguity only if documented; resolve returns structured selected/missing/ambiguous outcome; require raises if missing. Existing tryDispatch handles missing only: preserve old behavior, introduce dispatchIfPresent for that precise contract and attemptDispatch for Result capturing raised errors if useful. Do not silently change return type. Exact method resolution distinguish malformed pack, no applicable route, ambiguity and raised body error. Domain error fields specified in policy-contracts.md.
