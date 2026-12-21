# Wave E WIP review

Status: first authoring pass complete for futures, completion, subscriptions, and fibers.

## 1. Current WIP artifact

- `wave-e/futures-fibers.md`

## 2. Abstraction ordering now established

```text
Future<T>
  consumer-visible settle-once asynchronous outcome

CompletionSource<T>
  producer-side explicit settlement

FutureSubscription
  detachable readiness registration

Fiber
  low-level cooperative execution context
```

This ordering is deliberate. Public documentation should not force ordinary async users to understand parking generations, scheduler queues, or fiber wakeup mechanics.

## 3. Future state model

The staged Future documentation makes these observable states explicit:

```text
pending
  ↓ exactly once
fulfilled(T)  or  rejected(Error)
```

After settlement, the outcome is stable.

`value` and `outcome` are intentionally distinguished:

```text
value
  Some(v) only for fulfillment
  None for both pending and rejection

outcome
  None while pending
  Some(Ok(v)) on fulfillment
  Some(Error(e)) on rejection
```

That distinction is useful enough to state directly in the member docs.

## 4. Composition model

The WIP uses the same propagation vocabulary as `Option`/`Result`:

- `map`: fulfillment-side synchronous transform;
- `then`: fulfillment-side future-producing chain;
- `recoverWith`: rejection-side future-producing recovery;
- `flatten`: adopts nested future outcome;
- `all`: aggregate fulfillment/failure;
- `allSettled`: preserve every final outcome;
- `race`: adopt first settlement;
- `timeout`: mirror source unless timeout settles first.

This creates a coherent developer vocabulary across synchronous and asynchronous containers without pretending their control-flow semantics are identical.

## 5. Active Wave E blockers

### BLOCK-E1 — producer ownership versus public Future settlement

`CompletionSource` is conceptually the producer-side settlement handle, but `Future` currently exposes public:

```telos
settleValue(_ v: T) -> Future<T>
settleError(_ e: Error) -> Future<T>
```

This weakens the producer/consumer separation. Documentation can explain both surfaces, but should not claim CompletionSource is the exclusive producer capability until the API is reconciled.

### BLOCK-E2 — FutureSubscription low-level surface is public

`FutureSubscription` exposes public fiber/callback constructors and public `deliver()`, although its conceptual role is a registration handle created by Future internals.

Determine whether those operations are intentional low-level public API or should be internal.

## 6. Additional review questions

### Async rejection versus `@raises`

`Future.timeout` does not necessarily raise synchronously; the **returned future** rejects with `TimeoutError`. The existing Telosdoc `@raises` directive is phrased around raised errors and may be ambiguous for asynchronous rejection.

Recommendation: do not use `@raises TimeoutError` on `timeout` until the documentation guide defines whether `@raises` covers deferred Future rejection. Plain prose is unambiguous today.

### `Future.all` failure policy

Before final docs, verify which rejection wins if multiple inputs reject and whether settlement happens immediately on first rejection or after another condition. The top-level comment can safely say the result rejects when aggregate success becomes impossible only if implementation confirms it.

### `Future.race` empty input

Document only after verifying empty-input semantics. An indefinitely pending future, immediate error, or argument error are materially different contracts.

### Fiber protected resume

`try()` / `try(with:)` return `Dynamic`; current source says they capture runtime errors but does not make the result representation clear from the signature. Avoid speculative docs.

## 7. Public/implementation boundary

Current Future source includes useful implementation comments for:

- registration compaction;
- fiber parking;
- root-scheduler pumping;
- callback/fiber delivery internals;
- terminal-fiber observation.

Those should remain ordinary/internal implementation comments, not migrate into the public Future summary.

Similarly, the existing Fiber summary incorrectly calls Fiber a broad low-level interface for scheduling, I/O, garbage collection, and diagnostics. The staged replacement correctly narrows the concept to cooperative resumable execution.

## 8. Documentation density

`Future` deserves a rich entry point because its state machine and error behavior are not visible from the class name alone.

`CompletionSource` should be medium length: role + settle-once behavior + when to use.

`FutureSubscription` should stay short unless it remains intentionally public low-level API.

`Fiber` needs enough explanation to establish its place below Future, but not a scheduler tutorial.

## 9. Next Wave E actions

1. resolve BLOCK-E1/E2 during API stabilization;
2. identify authoritative concurrency semantic ownership;
3. verify `all`, `race`, `timeout`, and protected Fiber resume edge cases;
4. define Telosdoc convention for asynchronous rejection versus direct `@raises`;
5. run link/rendering checks.