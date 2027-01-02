# Evidence required for adoption

[Design index](../README.md) · 46 · Proposed contract

## Evidence map

Every row below is a future evidence requirement. No implementation result is claimed here. Use [semantic placement](../../../../../telos-semantic/tests/semantic/README.md) for facts and inference, [core placement](../../../../../telos-core/tests/README.md) for VM behavior and the real CLI for process exit and diagnostics. Record a selected test count for every filter.

| Contract | Existing discriminator | Additional evidence required |
|---|---|---|
| Progress and time | [Short sleep](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_sleep_liveness.telos), [empty wait](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_future_await_manual_fiber_rejected.telos) | [Long sleep](../foundation/02-timer-reproduction.md), injected empty polls and a target settling under unrelated queue pressure |
| Consumer versus driver | [Interleaving](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_coroutine_await_yield_interleaving.telos) | Three nested calls, failure after a wait, stale authority and a GC between every handoff |
| Native control and cleanup | [Ensure suspension](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_control_ensure_suspend.telos) | Discontinue during protected execution, migrated and restricted callbacks, displaced failure |
| Wake and event identity | [VM generation case](../../../../../telos-core/src/vm/mod.rs#L1195), [stale readiness](../../../../../telos-core/src/reactor/mod.rs#L693) | Slot reused after buffering, forced GC after target extraction, signal in the last-check window |
| Flow facts and metadata | [Mutation law](../../../../../docs/spec/lang/typing/type-tests.md#27-mutation-aliasing-and-refinement-invalidation), [frames](../../../../../telos-core/src/frame.rs#L104) | Paired positives and negatives, cold versus incremental equality and [fresh-process artifact checks](../typing/16-runtime-evidence.md) |
| Settlement and detached work | [Subscription detach](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_future_subscription_detach.telos), [owned failure](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_future_owned_failure_not_double_reported.telos) | Two observation sites, callback replacement, one report, no lost sibling |
| Structured execution | [Scopes](../universe/29-scopes.md), [cancellation](../universe/30-cancellation.md) | Scope cap, escaped handle, late cleanup, denial of ownership escalation and shutdown with work outstanding |
| Communication | [Select](../communication/35-selection.md), [channel](../communication/34-channels.md), [locks](../communication/36-mutex.md), [permits](../communication/37-semaphore.md), [barrier](../communication/38-barrier.md) | Enumerate small wait schedules, compare conservation counts and replay one minimal failing sequence |
| Custom driver | [Driver examples](../scheduling/23-custom-drivers.md), [mailbox](../communication/40-mailboxes.md) | Outside-Universe package, no privileged access, real observed order and no fallback FIFO |
| Performance | [Measurement method](../performance/43-measurement.md), [loaded workloads](../performance/44-load.md) | Raw matched data and semantic equivalence before optimization activation |

## First focused commands for a later implementation

From the worktree root, reproduce the [inline case](../foundation/02-timer-reproduction.md) and verify binary provenance. This existing short control exercises the corpus path.

```sh
TELOS_UNIVERSE_ARTIFACT='' RUST_MIN_STACK=33554432 \
TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=concurrency/concurrency_sleep_liveness.telos \
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test language-corpus \
  corpus::run_selected_case -- --exact --nocapture
```

Repeat the exact selector with the relevant fixture path for the changed contract. Check discovery if the harness has moved. No existing short control replaces a new discriminator. Keep competing Cargo jobs serial. Do not run release gates to establish a local transition.

## Receipt and stop rules

For each claim retain revision, binary build identity, run mode, fixture, expected transition trace, actual result, selected count, first differing event and remaining obligations. Identify whether the observation came from source inspection, a controlled driver, a live VM or a source-denied executable. A successful simulated schedule cannot establish platform wake behavior.

Stop integration if a stale right enters, an event changes owner, a generic witness is lost, a fatal fault becomes a guest result, a scope returns with owned work or a cleanup is silently dropped. Preserve the smallest trace and escalate ownership or semantic conflicts before changing an oracle. Route evidence to existing task and checkpoint owners. This plan carries no certification.
