# Detailed runtime policy contracts

## Shared engines and adapters

Each policy domain owns validated immutable configuration and mutable state engine, plus proxy Intercept and declaration DeclarationIntercept adapters. Adapters derive identity, selector, fixed generic arguments and selected-arm pack from their own typed invocation; they do not synthesize Invocation. Shared engine may use typed continuation () -> R if escape/evaluation laws allow; otherwise share classification, state transitions and key construction rather than forcing common invocation representation. Reified R check at heterogeneous cache boundary is mandatory. Attribute hidden storage remains per receiver/application and never serialized as live state.

## Memo algorithm

Attachment creates one bounded LRU. Key = selected selector (proxy only), fixed generic arguments, full selected-arm argument Pack, optional invalidation identity. No caller Site/S for declaration-local keys. Same mutable object argument is identity-based, not contents-based. Errors never insert. Read fresh entry, validate type, evict mismatch/expired, execute continuation once, insert only successful return. TTL measured from successful completion; expiry at now >= deadline. Document reentrant computation and no single-flight. If continuation invalidates cache while in progress, do not reinsert stale entry: capture generation and compare before insertion; test reentrancy. Epoch retention fix preferred: physically remove matching entries using bounded snapshot scan; retain in-flight generations only as needed or use cache-wide bounded invalidation generation; never allow unbounded selector map. Clarify invalidation over selector pattern vs exact selector.

Stats: hits count usable non-expired typed results, misses count attempted computations, expirations and invalidations separate, evictions capacity-only; clear removes entries and invalidation metadata as safe, preserves counters; resetStatistics resets counters only. Compatibility old store.clear may reset both. Errors in computation do not decrement misses. Counter overflow follows checked arithmetic policy.

## Retry algorithm

At most attempts deliveries; selected calls only unless explicit broad opt-in. First delivery immediate, between failed retryable attempts compute bounded nonnegative delay; no delay after last. Error predicate evaluated once per failure, original non-retryable error propagated unchanged. Exhaustion raises RetryExhaustedError(selector, attempts, cause). Delay failure propagates as distinct infrastructure error, not falsely count downstream failure. Backoff exponential saturation before multiply; cap >= initial, factor >= 1; jitter optional with injected deterministic random source, elapsed deadline optional. Never replay successful result. No transaction rollback or idempotency assumption; retries and failover may repeat side effects.

Circuit state transitions: Closed records failures; threshold opens with monotonic timestamp; admit when cooldown elapsed atomically in supported receiver execution -> Probing; other probes denied; success -> Closed, downstream failure -> Open, neutral rejection -> HalfOpen. state property reports effective state without claiming admission, does not mutate domain state. Counters scoped to attachment/selector; bounded selector partitions or explicitly documented maximum; if eviction resets safety state, reject new partitions or require configuration rather than silently evicting active circuit. No promise of multithread atomicity absent supported synchronization. Record reentrant admission tests.

## Rate and quota

Rate config rate >0, period >0, burst >0; token bucket starts full, replenish rate/period; each admitted call consumes one token, rejected calls do not deliver. Exact integer/rational accumulation retains fractional remainder across timestamp updates; saturation clamps and discards excess. Use overflow-safe multiplication/division or exact numeric capabilities; monotonic clock regressions do not create tokens. retryAfter computed ceil of deficit / refill rate, if meaningful. Zero quota budget permits no calls; refill nonnegative; count admitted calls, even if downstream raises, unless explicit alternative semantics. No implicit refund. Shared Budget intentional. Bound per-selector admission maps without silently resetting active quotas; explicit partition-limit rejection or declared growth with guardrails.

## Structured errors

Keep WeaveError hierarchy and DownstreamFailureError distinction; don't break Error constructor/message semantics. Candidate fields:
- RetryExhaustedError: selector, attempts, cause: Error
- CircuitOpenError: selector, state, retryAfter: Option<Duration> (probing may not have time)
- RateLimitedError: selector, retryAfter: Option<Duration>, scope
- QuotaExceededError: selector, remaining; retains RateLimitedError supertype for compatibility
- ContractViolation: selector, phase, label, expected type/shape and mismatch kind
- InvalidHandlerError / HandlerResultError / DuplicateHandlerError / AmbiguousDispatchError: candidate descriptors, reason, supplied type; avoid leaking private members or argument values
- ReplayMismatchError: index, selector, structured divergence

Use existing diagnostic/error model; verify subclass initialization and portable error fields. If cause retention cannot be represented, preserve original error via supported structured Result/report and track blocker, not message-only fiction. Never classify by message string. Configuration validation errors distinguish user argument vs policy rejection; static attribute failures use context.reject exact diagnostic.

## Observability failure and capture

Default observation should not change successful target behavior solely because sink fails unless explicitly configured fail-closed. Define sink failure mode, avoid swallowing original error with a secondary telemetry exception. Tracer nesting restored on every exit, including errors; sequence assigned at entry. Timing includes all inner retry/cache work as ordered. Metadata-only recording default avoids sensitive argument/result capture; explicit Tape/Spy capture controls, redaction and max records, overflow behavior (drop oldest/newest or stop capture) documented. Tape replay is active and may repeat effects; no automatic replay safety. Snapshot lists are immutable copies/frozen values, not views of mutable backing storage.
