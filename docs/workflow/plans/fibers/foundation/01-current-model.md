# What Telos runs today

[Design index](../README.md) · 01 · Source evidence

The checkout examined for this design is `candidate/foundational-consolidation-20261216` at `29140e0a574dfd0c747e14a8195d0dbee185e6ac`. These are source observations. The [timer experiment](02-timer-reproduction.md) has a separate binary provenance.

## Following a suspended read

A Telos call can reach `Future.await` several method calls below the entry closure. At a pending non-root wait the library obtains a park generation, appends a subscription and calls `park`. The VM saves the current stacks and may pick a successor itself. On settlement the subscription calls `System.wake`. The VM consumes a matching parked generation and enqueues the fiber once. A later executor resume restores the parked state. Only then does `await` inspect the settled outcome.

| Question | Evidence in this checkout | Implication |
|---|---|---|
| What survives? | [FiberObject](../../../../../telos-core/src/heap/fiber.rs#L74), [save and restore](../../../../../telos-core/src/primitive/fiber.rs#L29), [tracing](../../../../../telos-core/src/heap/trace.rs#L309) | A complete Telos call chain survives. Rust frames cannot be saved this way. |
| Who can resume? | [Manual validation](../../../../../telos-core/src/primitive/fiber.rs#L538), [executor admission and wake](../../../../../telos-core/src/vm/mod.rs#L691) | The consumer awaiting a value and the executor servicing a wait have different responsibilities. |
| Who picks the successor? | [Park](../../../../../telos-core/src/primitive/fiber.rs#L469), [dispatch completion](../../../../../telos-core/src/vm/dispatch.rs#L2109), [System](../../../../../packages/universe/src/system.telos#L125) | Replacing the Telos queue alone would leave native scheduling decisions active. |
| Who settles external work? | [Reactor delivery](../../../../../telos-core/src/vm/mod.rs#L1098) and [registry](../../../../../telos-core/src/reactor/registry.rs) | The VM currently settles target futures. A general executor needs a narrower event interface. |
| What is typed? | [Fiber](../../../../../packages/universe/src/concurrency/fiber.telos), [Future](../../../../../packages/universe/src/concurrency/future.telos), [subscription](../../../../../packages/universe/src/concurrency/subscription.telos) | Manual calls exchange `Dynamic`. Futures store `Option<Result<T, Error>>`. Subscription kind and state use strings. |
| How much work does completion create? | [runToTerminal](../../../../../packages/universe/src/concurrency/future.telos#L212) and [enqueue_completion_observer](../../../../../telos-core/src/vm/dispatch.rs#L1995) | An action with a terminal observer can create an additional fiber. Profile this path separately from switching. |

## History and authority

[CONC001](../../../../../docs/implementation/CONC001-fiber-scheduling/STATUS.md) records the earlier implementation. [CONC002's summary](../../../../../docs/implementation/CONC002-concurrency-control-and-failure-observability/STATUS.md) still lists proposed reactor work. Its [reactor checkpoint](../../../../../docs/implementation/CONC002-concurrency-control-and-failure-observability/C3-reactor-and-external-completion/CONC002.C3-CHECKPOINT.md) records completed work, and the [current reactor](../../../../../telos-core/src/reactor/mod.rs) contains timers, a registry and polling. Use the code to locate mechanisms and the checkpoint to locate historical receipts. Neither certifies this revision.

The [VM execution map](../../../../../docs/spec/arch/vm/execution.md) describes existing stack ownership. The [specification index](../../../../../docs/spec/README.md) governs accepted rules. A plan cannot change those rules. Preserve the [yield, await, yield fixture](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_coroutine_await_yield_interleaving.telos) as a behavioral constraint when changing the driver.
