# Wave E shadow audit

## Scope

`wave-e/` mirrors `Future`, `CompletionSource`, `FutureSubscription`, and `Fiber`. `wave-e.patch` is the normalized diff against current production source.

## Source-diff result

Automated patch filtering found:

```text
non-comment source changes: 0
```

The 253-line patch is documentation-only.

That is intentional. Direct Future settlement versus CompletionSource ownership and public FutureSubscription construction/delivery remain API-policy questions; the shadow documents current behavior conservatively rather than changing those surfaces.

## Documentation improvements captured

- Future is documented as a pending -> fulfilled/rejected settle-once outcome.
- `value` versus `outcome` observation is distinguished.
- `await` returns fulfillment or re-raises rejection.
- Future composition is framed around fulfillment/rejection propagation rather than scheduler mechanics.
- `CompletionSource` is documented as the explicit producer-side helper without claiming exclusive producer authority.
- FutureSubscription is documented primarily as a detachable readiness handle.
- Fiber is documented as cooperative, single-threaded, and non-preemptive.
- Fiber `try` is documented as capturing uncaught fiber failure into the erased return channel.
- yielding across a native callback boundary documents the catchable `CannotYieldAcrossNativeFrame` restriction.
- scheduler parking generations, root pumping, registration compaction, and other runtime machinery stay outside public entry points.

## Intentionally conservative areas

- direct `Future.settleValue` / `settleError` remain public in current source;
- FutureSubscription public constructors and `deliver()` are not promoted as ordinary application APIs;
- no fairness, parallelism, thread-safety, structured-concurrency, or cancellation-propagation guarantees are invented;
- asynchronous rejection is described in prose rather than misusing `@raises`.

## Promotion requirements

1. run Telosdoc declaration-link/render checks;
2. verify current aggregate/timeout/fiber signatures immediately before promotion;
3. keep E1/E2 ownership questions conservative unless separately ratified;
4. refresh the shadow against current production source;
5. because this patch is documentation-only, no runtime/compiler source change is required solely to promote Wave E.