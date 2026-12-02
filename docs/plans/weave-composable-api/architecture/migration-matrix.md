# Symbol and module migration register

Current root manifest is src/.telos, plus per-domain .telos manifests. These are authored imports/exports, not generated build caches. Update expose, from imports, and exact selector export declarations as needed; see callables/functions.md for module route exports. Preserve module identity and authority; changing file path is not automatically a harmless alias.

| Existing export/group | Canonical destination | Compatibility treatment |
|---|---|---|
| Weave, Weaver | composition functions | legacy adapter with last-added-first order; retire after approval |
| lru, cached, retry, quota | cache/resilience/admission attributes | keep existing application identity where possible |
| metered, circuitBreaker, rateLimit, Handles | quota, circuit_breaker, rate_limit, handles | alias only if identity semantics proven; otherwise separate adapter and migration note |
| Memoize, MemoRule | cache configuration/advanced controlled attachment | maintain old stateful interceptor as explicitly legacy |
| MemoKey, MemoEntry, Lru | internal/cache state | remove from root after consumer review; Lru possible foundational extraction |
| Retry, RetryPolicy, Backoff, Sleeper, NoSleeper, RecordingSleeper | resilience config and collaborators | Retry old stateful form advanced adapter; don't silently share runtime state |
| CircuitBreaker, BreakerScope, BreakerState, Circuit | resilience config/status and internal engine | Circuit mutation advanced/internal, read-only status public |
| TokenBucket, RateLimiter, Budget, Metered | admission config, Budget, Quota | old Metered alias; token engine internal |
| Outcome, CallRecord, CallSink, Recorder | observe, metadata CallRecorder | **Recorder name collision**: rename metadata-only current Recorder to CallRecorder; old observe/intercept path may alias old type, cannot export two root Recorder types silently |
| Tracer, Tracing, Timing, LeanTiming, TimingRecord, TimingSink, LatencyStats, Histogram | observe functions/instruments/reports | low-level handlers advanced; LeanTiming benchmark/internal |
| Spy, CallLog, Observed, Stubs, Stubbing | testing Spy<S>, Stub<S>, snapshots | old Spy(log) interceptor becomes SpyInterceptor/Observing internal/advanced; CallLog remains advanced; root constructor collision needs explicit migration |
| Take, Tape, Recording, Divergence, Replay, Expect | testing Recorder<S>, Tape, reports, assertion adapter | Tape.replay(on:), old Replay.against adapter; testkit-specific Expect isolated if supported |
| Phase, Clause, Contracts, Rewrite, Substitute | contracts/configuration | erased Clause private, phase semantic report public, low-level adapters advanced |
| Same, MapResults, Attempted, Measured, Deferred, Maybe, Catching, Timed, Postponing, Quieting | transform functions and type aliases | legacy map aliases/handlers advanced; preserve tuple map if new Measurement changes shape |
| Revoker, Gate, RevocableGrant, Grant | capability revocable/gating and resources | old Grant.revocable adapter, proxy getter alias if supported |
| TypeText, Mirror, MethodIndex, CompatIssue, CompatReport, SurfaceCompat, Conformance | reflect | preserve exact vs rest and oracle; Compatibility facade if useful |
| Snapshot, SnapshotField, Inspector, FieldDelta, SnapshotDiff | reflect/inspection | old standard snapshot documented active, no silent safety claim |
| MultimethodCase, ArmNode, Multimethod | dispatch | case descriptor public only if immutable/semantic; trie internal |
| Binding, Registry | dispatch core | binding view immutable, cache private |
| Composite, Broadcast, Failover, Send | dispatch/delegation | direct functions, checked dynamic boundary explicit; low-level Send remains where semantics distinct |
| Attempt, Packs, Viewer | internal/foundational review | compatibility weave.support path needed by attribute-lab |
| BenchResult, Bench, fixtures | dev/test/bench support | migrate only after manifest cross-target proof |
| all existing Weave errors | errors / domain structured reports | keep subtype identity and old constructors where possible |

Actual external consumer found: packages/attribute-lab/examples/http/src/main.telos imports Weave, Tracing, Tracer, MethodIndex and Packs. Audit exact usages and migrate to tracing(target, into: tracer), preserve explicit surface/viewer. Search imports, qualified names and selectors across docs, tests, fixtures, benchmark and executable artifact consumers. Do not global replace unrelated dirty files.

## Migration sequencing for collisions

First introduce nonconflicting CallRecorder, SpyInterceptor and new testing-domain Recorder/Spy. Migrate own uses and downstream imports explicitly. Preserve old domain path with old semantics during compatibility window. Switch root export only after deprecation decision and tests; no fake overload returning two unrelated nominal types from same type name. If root compatibility and canonical names conflict, prefer new canonical domain imports during transition. Document source break before removal. Attribute alias metadata, reflected names, slot identity, persisted artifacts and executable behavior require separate gates; source alias is insufficient proof.

## Export checklist

For each domain create authored .telos module index, import exact module function selectors, export only supported arms; confirm root re-export works for overloaded targetless/target forms and generic functions. Test package external imports, reflection of module behavior and named aliases. Internal source declarations must be inaccessible to external packages, not merely absent from root index if submodule remains exposed. Preserve fixtures/test support outside production public API; check Archon test root and cross-target packaging first.
