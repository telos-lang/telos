# A pending timer mistaken for quiescence

[Design index](../README.md) · 02 · Source evidence

## Observation

The following inline source ran from the worktree root. The existing debug executable reported Telos 0.1.0, source revision `201284b75064508405a0c8715d63218a615f0d39` and live Universe. The command compiled the Universe from source. It supplies no runtime benchmark.

```sh
RUST_MIN_STACK=67108864 ./target/debug/telos --plain dev run --source 'System.sleep(Duration.milliseconds(20)).await
print("20ms completed")
System.sleep(Duration.milliseconds(250)).await
print("250ms completed")'
```

The first marker printed. The second await raised at `future.telos:166` and the process exited 70. The essential output was

```text
20ms completed
× await: the future is still pending and the scheduler is empty; nothing can settle it
```

The checkout was `29140e0a5`. A scoped diff against the executable's reported revision showed no changes in `telos-core/src/reactor/`, `telos-core/src/primitive/system.rs`, `packages/universe/src/system.telos` or `packages/universe/src/concurrency/future.telos`. Other VM files differed. A fresh build at the implementation revision must establish its own result. No elapsed time was measured. Explicit module imports fail in the context-free inline command, so use the prelude names above.

## Causal account to test

1. [Root await](../../../../../packages/universe/src/concurrency/future.telos#L160) calls [runScheduled](../../../../../packages/universe/src/system.telos#L131) and treats an unsettled target on return as unable to progress.
2. [nextScheduled](../../../../../telos-core/src/primitive/system.rs#L247) drains current completions and may wait once. It then returns an optional runnable.
3. [idle_wait](../../../../../telos-core/src/reactor/mod.rs#L324) caps that poll at 50 ms. A return can precede the earliest deadline. The [VM wrapper](../../../../../telos-core/src/vm/mod.rs#L1109) drains any events that arrived.
4. An empty queue ends the pump even if a timer remains registered. The [existing 20 ms case](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_sleep_liveness.telos) need never cross this boundary.

The failure is consistent with confusing an empty poll with loss of all progress sources. Increasing the cap only moves the counterexample to another deadline. Repeating an unconditional blocking poll would strand work when there are no remaining sources.

## Discriminator and expected correction

Inject clock readings at 0, 50, 100, 150, 200 and 250 ms. Retain one active registration through all early returns. Expect five waits, one settlement and no busy spin. Also deliver an unrelated event midway, return early with no event, and expire two timers in a single drain. The target wins as soon as its outcome is available. An empty pending future with no eligible producer must still report quiescence.

On a real clock require both markers in order and a successful exit. A slow test host can oversleep and hide the original bug. Record registrations and poll results in the controlled test. See [progress](../scheduling/18-progress.md) and [time](../scheduling/20-time.md).
