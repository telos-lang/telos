# Working with cooperative fibers

This record tracks the implementation that started on `d4be6cac8`. The [design index](README.md) describes the broader proposal. The code examples here use the names defined in [universe.concurrency](../../../../packages/universe/src/concurrency/.telos). New names require an explicit import. The prelude stays small.

## Choose an entry point

| Need | API | Example |
|---|---|---|
| Run related work and join before leaving | `TaskScope.run`, `bounded`, `collect` | [Tasks](../../../../telos-core/tests/fixtures/language/concurrency/structured_tasks.telos) |
| Stop waiting without cancelling another owner’s operation | `CancellationSource`, `CancellationToken.await` | [Competing outcomes](../../../../telos-core/tests/fixtures/language/concurrency/structured_cancellation.telos) |
| Delay cancellation through cleanup on this fiber | `token.masked` | [Overlapping waits](../../../../telos-core/tests/fixtures/language/concurrency/structured_masking.telos) |
| Own services beyond a local scope | `ServiceSupervisor`, `ServiceFailure` | [Shutdown and ordered reporting](../../../../telos-core/tests/fixtures/language/concurrency/structured_supervisor.telos) |
| Separate a producer from its readers | `CompletionSource<T>.observation` returns `FutureView<T>` | [Mailbox](../../../../telos-core/tests/fixtures/language/concurrency/communication_mailbox.telos) |
| Send one value to one consumer | `Channel<T>`, `Sender<T>`, `Receiver<T>`, `ChannelSelector<R>` | [Selection](../../../../telos-core/tests/fixtures/language/concurrency/communication_selection.telos) |
| Protect an operation across a wait | `Mutex<T>.withLock`, `Semaphore.withPermits` | [Mutual exclusion](../../../../telos-core/tests/fixtures/language/concurrency/communication_locks.telos) |
| Coordinate a generation of participants | `Barrier`, `BarrierParticipant` | [Reset and cancellation](../../../../telos-core/tests/fixtures/language/concurrency/communication_barrier.telos) |
| Deliver every update or just the latest | `Broadcast<T>`, `Latest<T>` | [Subscriber lifetimes](../../../../telos-core/tests/fixtures/language/concurrency/communication_distribution.telos) |
| Produce typed values and a terminal result | `Generator<Y, R>`, `Coroutine<Y, S, R>` | [Close during cleanup](../../../../telos-core/tests/fixtures/language/concurrency/structured_generator.telos) |
| Ask different questions on one stack | `Next<Q, R>.create`, `Port<Q>.ask`, `Reply<A>` | [Different reply types](../../../../telos-core/tests/fixtures/language/concurrency/typed_execution.telos) |
| Choose the next turn in application code | `Executor`, `Scheduler`, `Runnable`, `Turn` | [FIFO and reverse order](../../../../telos-core/tests/fixtures/language/concurrency/programmable_executor.telos) |
| Replay a simulation with logical deadlines | `ManualClock`, `MutPriorityQueue`, `Executor` | [Deterministic driver](../../../../telos-core/tests/fixtures/language/concurrency/simulation_driver.telos) |
| Inspect a bounded history of turns | `Executor.enableTracing`, `trace`, `disableTracing` | [Trace overflow](../../../../telos-core/tests/fixtures/language/concurrency/scheduler_trace.telos) |
| Build a custom driver | `Execution.create`, `Execution.suspend`, `Continuation.resume`, `Continuation.discontinue` | [Single-use rights](../../../../telos-core/tests/fixtures/language/concurrency/execution_continuations.telos) |

## Joining and cancellation

```telos
from universe.concurrency import TaskScope

let answer = TaskScope.run |scope| {
  let first = scope.spawn(|| { 21 })
  let second = scope.spawn(|| { first.await + first.await })
  second
}
print(answer.await)
```

The first body runs once. The second reads its result twice. The returned handle remains readable after the scope has drained. A returned error object is an ordinary success. A raised error fails the task. A cancellation request has its own reason and an identity checked at observation.

Use `spawnCancellable` when the body needs a token. A deadline requests cancellation. An uncooperative body can delay exit. Successful admission counts against the live limit during waits and cleanup. A bounded scope also limits queued work. Producers can use `trySpawn` to avoid waiting for capacity.

A token can have several observers. Use `token.masked || { ... }` for a short cleanup that must finish even if the task is already cancelling. Requests still set `isRequested` and notify other observers. Only this fiber's checkpoints and cancellable waits defer delivery. Nested masks on the same fiber share one entry. Returning or raising restores the previous behavior. The next checkpoint raises if the request remains pending. A masked wait on an absent producer can prevent the scope from draining.

Use `token.awaitObservation(view)` when the observing task may withdraw from an executor result. A channel selection can include the same result with `onObservation`. The view exposes `map` and `timeout` and keeps the resulting settlement rights private.

A `ServiceSupervisor` runs independent services on the system queue. The owner can request cancellation or simply close admission and wait. Each failure retains its task identity and original error in completion order. `takeFailure()` consumes a report. `close()` joins all services and claims reports still pending. `failureAt` remains a historical lookup until the supervisor itself is released. Starting a replacement requires a new submission. The supervisor never replays side effects on its own.

## Scheduling from an application

```telos
from universe.concurrency import Executor, Runnable, Scheduler

let stack = List<Runnable>()
let policy = Scheduler(
  enqueue: |ticket| { stack.append(ticket); () },
  next: || { stack.popLast }
)
let driver = Executor(policy, budget: 2)
let a = driver.spawn(|turn| { 4 })
let b = driver.spawn(|turn| { 5 })
print(driver.runUntil(b))
print(a.isReady)
driver.close()
```

This policy picks the most recent admission. The first two observations are `5` and `false`. A continuous stream of arrivals can starve older work. Use `Executor.fifo()` when admission order should govern. A ticket exposes a sequence number. Its issuer retains the action and checks object identity before entry. If a policy loses or replays an admission, inspect `snapshot.fault` and use `recover` to issue fresh tickets to a replacement policy.

For structured work under that policy, call `TaskScope.submit(|scope| { ... }, on: driver)`. The parent and every child run on that executor. A host drives the returned view with `driver.runUntil(view)`. A job already on the same executor uses `view.await`. The [structured driver example](../../../../telos-core/tests/fixtures/language/concurrency/structured_executor.telos) checks this distinction during cleanup and shutdown. The optional `limit:` and `pending:` arguments cap running and queued children. Use `cancellation:` for a parent token or `timeout:` for a deadline measured from the first scope turn. A parent cancelled before entry prevents the body from starting. A child in cleanup continues to count against the limit.

`TaskScope.collect(work, on: driver)` snapshots the list before submission and returns a view of outcomes in input order. The bounded form accepts the same limits. `ServiceSupervisor(on: driver)` runs long-lived services on that driver. Closing the supervisor joins its services and leaves the executor under its caller's control. `task.observation` exposes the same outcome as `join()`. A task cannot wait on itself through a view acquired before its first turn.

Arrival records become visible to the policy at selection time. Settling a future never invokes the scheduling policy inside a resource handoff. A custom policy runs inside a VM boundary that refuses suspension. If a callback admits work indirectly, the next decision sees it. A failed enqueue leaves the accepted job in the executor's ledger. Recovery revokes all previous tickets, including copies the failed policy retained before it raised.

A turn ends on yield, a pending wait, return or failure. `turn.checkpoint()` charges one unit of the current cooperative budget. Ordinary instructions never spend that budget implicitly. Drivers can run one turn, a positive turn limit, all ready turns, or drive to a target. `close()` stops admission and drains existing obligations. Use `closeReady(limit)` to spend at most that many turns without blocking or `close(timeout: duration)` to stop starting turns after a deadline. A false return leaves ownership intact so the caller can supply pending input and continue. The executor rejects fresh submissions as soon as closing begins. A previously accepted child can still move from the pending queue to a live slot. `pendingWaits` returns a copy of the wait numbers.

A [frame loop](../../../../telos-core/tests/fixtures/language/concurrency/frame_driver.telos) can lend `runReady(2)` two turns and return control to the host. A root drive can run compatibility producers when a job needs them. A nested drive can deliver a ready event and run its own turns. It returns to its caller when progress depends on another queue. When both queues remain ready, that drive alternates between them. An event that completes the requested result ends the drive before another job enters.

For diagnosis, call `driver.enableTracing(64)` before submission. The frozen queue at `driver.trace.events` retains the most recent 64 transitions. Check `dropped` before treating the history as complete. The snapshot counts admissions, event polls and actual turns separately. A job keeps the first admission number as its ID. Each later admission has its own number, and a wake names the same wait as its park. Recording excludes guest values, fibers and scheduling tickets. It stops when the driver receives `disableTracing()`. Snapshots taken earlier remain readable. The trace covers executor transitions. System queue and OS event history remain separate.

## Inspect a stalled executor

Use `driver.inspect` when the counter snapshot cannot explain why work has
stopped. The [inspection types](../../../../packages/universe/src/concurrency/observation.telos)
include pending waits, direct dependencies, matching external interests,
the nearest remaining delay and strongly connected groups of jobs. Use the
pair of executor and local job or wait numbers when comparing snapshots.
Target numbers identify heap objects in one VM. They grant no scheduling
rights.

```telos
from universe.concurrency import Executor, Future, WaitProgress

let driver = Executor.fifo()
let gate = Future<Int>()
let answer = driver.spawn(|turn| {
  turn.waiting("read table", || { gate.timeout(Duration.seconds(30)).await })
})
driver.runOne()
let before = driver.inspect
print(before.progress === WaitProgress::External)
print(before.waits.peek.unwrap.label.unwrap)
gate.settleValue(42)
print(driver.runUntil(answer))
print(driver.inspect.interests.size)
```

The sample prints `true`, `read table`, `42` and `0`. The earlier snapshot
still describes the timer. A different executor waiting on `answer` cannot
infer that timer from VM-wide activity. Its producer is unknown unless it
can follow a registered dependency.

A cycle can coexist with a runnable branch, timer, cancellation path or
unknown sender. Read the flags on each cycle. They include indirect exits
through other parked jobs. Quiescence expresses what the driver can see.
It cannot prove deadlock or authorize cancellation. The VM supplies weak
object identities and live registration facts. Universe builds the graph
only on inspection. Copying a snapshot costs space proportional to the
dependencies it exposes. Nested aggregates can share a description.

## Inspect a failure

Import `Raised`, `RaiseOrigin`, `TraceFrame` and `Traceback` from
`universe.diagnostic.error`. `Raised.capture` keeps the success type of a
zero-argument function. `Function.attemptRaised()` accepts an erased
callable. A handler can read `Raised.current` and use `rethrow()` to keep
the original site. Throwing the same value again creates another occurrence.

A failed fiber or future exposes `raised`. An explicit rejection keeps
`raised.isNone` even after observation. Reading `outcome` never throws.
Two awaits of a thrown failure share a producer and can have different last
frames. Compare them with `sameOccurrence`. If cleanup replaces a pending failure, `displaced` exposes the previous
occurrence. The last retained link indicates any truncation beyond eight
displacements. A successful `inspectFailure` callback forwards the
original failure. A callback that raises gives the
derived result a new failure. The [diagnostic checkpoint](../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md)
tracks the remaining class and trait migration.

## VM and compatibility

- The VM saves Telos frames, values, control records and open upvalues. The stack remains stackful. No host thread or separate VM is allocated per task. An unsupported native reentry still rejects a switch.
- The public execution operations reuse the existing fiber transfer path. A generation check protects entry even through aliases of `Fiber.current`. The private resume signal delivers a guest error at the suspended call. An `ensure` block may suspend while unwinding.
- The executor retains the running turn across a switch and restores the previous binding on return. A fiber identity check keeps a manual child from inheriting its caller's scheduling authority. A pending future supplies a registration function. The driver owns the next continuation before installing that interest.
- `System.runScheduled()` remains the compatibility drain. Root `await` revisits its own target between deliveries and turns. When it cannot make progress, it reports scheduled failures from this drive. Errors that predate the wait remain separate. A completed target wins over unrelated failures. `System.runOne()`, `runReady` and `runUntilIdle` never wait on a future deadline. `System.yield()` reserves a new turn directly at the queue tail.
- Existing mutable futures still support `settleValue` and `settleError`. A producer can instead publish a distinct read-only object through `observation`. A fulfilled timeout retires its private timer. Timing out a waiter leaves the source operation alone.
- The checker treats a possible call in a guard as a possible mutation. A later match arm still sees the original scrutinee snapshot. The underlying mutable binding may hold another value. The artifact reader separately validates portable field order and restores the checker's native ordering after relocation.

## How to exercise the implementation

The [invoice pipeline](../../../../examples/concurrency_pipeline.telos) runs a producer and a consumer under one application policy. The two-slot channel makes a fast producer wait for its consumer. Cancelling the scope also withdraws pending sends and receives. The producer closes the channel in cleanup. The consumer totals the remaining lines before leaving the scope.

These commands use a private Universe artifact. Build and test from the consolidation checkout. The explicit image preparation keeps an unexpected rebuild out of a measured run.

```sh
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
export RUSTC_WRAPPER="$(command -v sccache)"
export RUST_MIN_STACK=67108864
store="$CARGO_TARGET_DIR/fibers/current"
mkdir -p "$store/tmp"
export TMPDIR="$store/tmp"
export TELOS_UNIVERSE_SOURCE=live
export TELOS_UNIVERSE_ARTIFACT="$store/universe.telosc"
export TELOS_UNIVERSE_STATE="$store/state"

cargo build --locked -p telos-cli --bin telos
target/debug/telos --plain universe ensure --state "$TELOS_UNIVERSE_STATE" --output "$TELOS_UNIVERSE_ARTIFACT"
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
export TELOS_TEST_FULL_TELOSC_PATH="$TELOS_UNIVERSE_ARTIFACT"
target/debug/telos --plain dev run examples/concurrency_pipeline.telos
cargo test --locked -p telos-core --test language-corpus corpus::concurrency -- --exact --nocapture
cargo test --locked -p telos-core --test core \
  modules_concurrency_artifact::generic_job_resumes_after_source_denied_package_loading -- --exact
```

The [artifact test](../../../../telos-core/tests/core/modules/concurrency_artifact.rs) compiles a generic provider, removes its sources and compiles a client against its artifact. The test removes both package directories before launching a fresh process with source bootstrap disabled. The client starts two jobs with different type arguments, yields both, collects garbage and checks both type tests and results after resumption. It then runs a last-in-first-out scheduler from the consumer package. The second job completes while the first remains pending.

## Implementation choices and limitations

- A custom scheduler is a pair of closures. Its queue can use any Telos data structure. The default FIFO selects directly from the admission queue. The executor retains each admitted action independently of the policy. This costs a map entry and a ticket per ready turn. A policy must finish each callback without blocking. A CPU loop that never yields can starve other work.
- A suspended execution names a fiber and a generation. The semantic checker enforces access to explicit initializers, including a direct class call and a parent initializer. The VM separately checks the generation, the state and the native call boundary. An attempted transfer that fails those checks leaves the current right usable.
- Tokens distinguish the issuing reactor, source, slot and generation. The VM roots a whole extracted batch while invoking guest callbacks. It returns unattempted deliveries to the queue if a callback fails. The default reactor remains shared by the VM. A bounded poll may end early while the registration is still active.
- The old hash fixture declared a trait witness but inherited the ordinary `Object.hash` selector used by `MutSet`. The first call therefore completed without yielding in the baseline. The [guard test](../../../../telos-core/tests/fixtures/language/concurrency/concurrency_fiber_restricted_yield_guard.telos) now exercises the actual selector. It checks the exact refusal class, absence of partial mutation, a subsequent legal yield and successful retry.
- A failure has an original guest value and a separate occurrence. Explicit rejection stores the value alone. An executor can inspect pending waits without tracing every turn. Both APIs use existing classes, sums, generics and closures. They introduce no syntax, effect declaration or implicit preemption.

## Where the implementation saves work

- Manual and scheduled first entry share the same argument and closure checks. The common fixed-arity entry borrows its arguments. A rest parameter still receives a real pack, including an empty one. Spawn diagnostics reuse the last source location through a weak reference. A source replacement invalidates that lookup.
- The VM moves stack buffers on a switch. A saved fiber carries the guard state of its own activation. Changing the active fiber does not copy all its frames. Generic calls still check the same constraints. A structural proof builds the class index on demand and shares it only for that query.
- A future stores its first observer inline. A second observer allocates a list. Settlement removes both fields before delivering callbacks in registration order. A callback can detach a later observer, collect garbage or subscribe to the settled result. Cancellation of a wait respects a value or error that was already committed when the cancellation callback ran.
- A channel stores the oldest message in a typed slot. A second buffered message allocates a queue. A receive reserves newly available capacity for the oldest blocked sender before waking that sender. This avoids queue operations at capacity one and preserves FIFO order for larger capacities.

## Debug measurements

The [fiber benchmark](../../../../benchmarks/concurrency/fiber_costs.telos) checks each token and counts two raw transfers for a call and its matching yield. Each process warms up once and measures ten passes. The local comparison used 256 iterations per pass on both builds. The file defaults to 4,096. Startup, source compilation and printing are outside the guest intervals. The last column of the CSV records the separate drain time.

Both executables came from the same dirty checkout based on `d4be6cac8`. The baseline includes the earlier concurrency implementation. The candidate adds the VM, observer, channel and scheduling changes described here. Its image predates the final stalled-root diagnostic, which the cost benchmark never enters. The host was an Apple M1 Pro with 16 GiB on AC power, running unoptimized debug builds with Rust nightly `af3d95584`. The host also ran other work. Tracing was off and the GC used its normal settings.

For each workload, take the median nanoseconds per unit within each launch. The first two columns below are medians of those launch medians. Within each of the ten pairs, divide the baseline cost by the candidate cost. The ratio column reports the median of the ten ratios, followed by their middle 50% range. A ratio above one means less time per operation on the candidate. Launch order reversed after each pair. All 1,600 measured rows had the expected operation counts and checksums.

| Unit | Before, ns | After, ns | Paired ratio | Middle 50% | Faster pairs |
|---|---:|---:|---:|---:|---:|
| Control iteration | 1,611 | 1,622 | 0.98 | 0.94–1.00 | 3/10 |
| Create, start and return | 21,748 | 14,823 | 1.46 | 1.39–1.61 | 10/10 |
| Create and read a ready future | 526,324 | 207,491 | 2.51 | 2.31–2.70 | 10/10 |
| Raw transfer | 6,520 | 6,314 | 1.04 | 1.00–1.09 | 8/10 |
| Resume and suspend a continuation | 359,389 | 366,342 | 0.96 | 0.91–1.07 | 4/10 |
| Await an already settled result | 110,938 | 61,725 | 1.72 | 1.67–1.86 | 9/10 |
| Scheduled turn | 136,638 | 145,480 | 1.00 | 0.92–1.03 | 5/10 |
| Capacity-one send and receive | 2,206,503 | 625,843 | 3.52 | 3.23–3.65 | 10/10 |

Starting a fresh fiber, observing a future and moving a buffered message improved consistently. The raw transfer difference was small. For continuation and scheduler costs the middle range crosses one. These measurements leave both costs unresolved. The raw CSV, build identities and process logs are in the local `target/fibers` directory and disappear when the build directory is cleared.

### Stack pressure, delivery and queueing

The [stack benchmark](../../../../benchmarks/concurrency/fiber_pressure.telos) kept recursive calls alive and verified their returns after the last transfer. Median time per transfer was 6.02 µs at depth 1, 5.93 µs at depth 10 and 6.55 µs at depth 100. The 190 rows include shared and independent wait sources, forced collection before and after release, and churn. Each population held 16 fibers. Retained bytes at large populations remain unmeasured.

The [channel benchmark](../../../../benchmarks/concurrency/channel_costs.telos) ran ten samples of 512 messages per case on each image. Median time for a try-send and try-receive fell from 2.12 ms to 0.68 ms at depth one, and from 2.74 ms to 1.83 ms at depth eight. The raw queue control at depth one took 1.13 ms and 1.19 ms respectively. A single buffered element avoids this queue work. These runs used one process per image, so use the alternating comparison above for the main estimate.

The [executor benchmark](../../../../benchmarks/concurrency/executor_load.telos) compared the built-in FIFO with a FIFO written as two policy callbacks. Each consumer first parks, then reads one result and checks its order. The driver checks turn, poll and admission counts and drains to zero. With 64 consumers and one arrival per service opportunity, the median of the ten within-run median wake delays was 1.95 ms for the built-in queue and 3.62 ms for the custom queue. When all 64 arrived together the medians rose to 140.59 ms and 269.59 ms. These are debug observations under load. A burst can keep many consumers waiting even when every wake is correct.

### Skynet

[Skynet](../../../../benchmarks/concurrency/skynet.telos) creates 1,111,111 fibers, including a million leaves. Each parent allocates all ten children before entering any of them. Both [Wren](../../../../benchmarks/concurrency/skynet.wren) and Telos yielded `499999500000`. The Telos benchmark uses an indexed list walk and checks that each child yields an integer. The Wren version uses its usual iteration protocol.

| Debug run | Whole process elapsed | Process CPU, user + system | Guest interval |
|---|---:|---:|---|
| Telos | 305.00 s | 257.19 s | 290.94 s elapsed |
| Wren 0.4.0 | 7.17 s | 2.19 s | 1.67 s CPU |

The two guest clocks measure different quantities. Compare the process columns directly. They include startup, compilation, the full tree and teardown. This is one run per runtime on a shared host. The Wren executable used the vendored sources with `debug_64bit`, `-DDEBUG`, `-g` and `-O0`. The benchmark does not hold a million stacks live at once.

A separate 10,000-leaf probe used the same iterator loop on both Telos builds. The first profile spent 146 of 215 samples resolving runtime conformance. Building the declaration-to-class index accounted for most of the repeated work there. After the change the second profile had no samples in that builder. Both probes returned `49995000`. The indexed full run uses a different loop, so the probe cannot establish a speedup for that run.

## Focused verification

The measurements above and the original verification table below predate wait inspection and occurrence identity. See the [later checks](#inspection-and-occurrence-checks) for coverage of those changes.

The cooperative VM and Universe changes are `IMPLEMENTED` and `FOCUSED_TESTED`. The design index still contains proposals. This record covers the behavior and checks described here.

Use the [design validation map](delivery/46-validation.md) to distinguish these checks from release criteria. The original 250 ms sleep failed with a pending-future error after the first idle interval. The corrected [progress fixture](../../../../telos-core/tests/fixtures/language/concurrency/scheduler_progress.telos) completes both sleeps, stops at the requested result and leaves unrelated work available for another drive.

| Surface | Verification |
|---|---|
| VM and reactor | 57 tests passed, including stale wake, cancellation, bounded cross-source delivery, recovery after a failed delivery, generic evidence and root result retention through a collection. Two informational timing pilots were ignored. |
| Semantic analysis | 17 tests passed across `suspension_`, `integration::data_constructor_visibility` and `resumed_contract_projection`. These cover capture edits and undo, opaque calls in guards, access to explicit initializers and a removed constructor selector in a resumed session. |
| Artifact import | The `callable_flow_fields` unit test passed. It distinguishes portable sort order from native lookup order and checks malformed input and allocation rollback. |
| Incremental publication | Adding the job ID changed the private `Admission` initializer from two parameters to three. Reusing the previous build originally republished the removed selector. The [snapshot producer](../../../../telos-semantic/src/session.rs) now checks current authority before revalidating a cached contract. Replaying both generations produced exactly the same 74,880,611 bytes as a clean build. The CLI ran the invoice with artifact regeneration disabled. |
| Package execution | The fresh-process test passed with both package directories removed. It verified an explicit reverse-order scheduler after the generic suspension and collection checks. |
| Concurrency corpus | All 148 fixtures in the earlier run have a passing observation across debug runs, including 129 positive and 19 negative cases. The first runs passed 123 of 126 positive and 16 of 19 negative cases. The final focused rerun passed six positive cases and three negative cases, covering every initial failure, the two previously pending cases and the failure-window regression. |
| Current image | A separate five-case rerun covered root exit, scheduler isolation and shutdown, cancellation during notification and self-observation. The initial corpus runs used the image before the stalled-root diagnostic. The focused reruns used the updated image. See `target/fibers/coverage.csv` for each fixture's passing log and configured image digest. |
| Application use | The invoice printed `Invoice total in cents: 1500`. All 80 rows of the default fiber cost benchmark passed their count, checksum and clock checks. |
| Rejected client code | The checker refused a hand-built continuation, a reply of the wrong type, a channel payload of the wrong type, a cancellation request from a read-only token and a settlement attempt through a read-only observation. |
| Native declarations | The generated surface check reported 592 primitive declarations. The two latest internal entries deliver a single ready event and guard a scheduling callback against suspension. Regeneration also picked up documentation drift on existing Selector, Bytes and Error records. |

### Corrected fixtures

The saved starting build reproduced the combined async fixture's early-settlement mismatch and the combined coroutine fixture's empty-scheduler failure. The dedicated [terminal-completion case](../../../../telos-core/tests/fixtures/language/concurrency/concurrency_future_async_multi_await_terminal_completion.telos) requires an async result to stay pending until the final return. The [wrong-authority case](../../../../telos-core/tests/fixtures/language/concurrency/concurrency_future_park_wrong_authority.telos) reserves a parked fiber's resumption for its registered wake. The combined cases now check both rules, including the late error and the final return to the original consumer. The backoff check uses exact nanoseconds and rejects fractional milliseconds.

Three fixtures that imported `Future` still expected name resolution to fail. They now require the runtime errors for an empty race, a negative timeout and a stalled root wait with a failing scheduled computation. The [failure-window case](../../../../telos-core/tests/fixtures/language/concurrency/scheduler_failure_window.telos) checks attribution and one-time consumption. [Duplicate admission](../../../../telos-core/tests/fixtures/language/concurrency/duplicate_queue.telos) and [root exit](../../../../telos-core/tests/fixtures/language/concurrency/root_drive_stale.telos) moved out of the pending directory. The root case observes the queue during its final scheduled turn without an explicit drain.

The checkout already held changes to the shared Universe artifact. The debug runs used private artifacts under `target/fibers`. Release builds, the full workspace suite and long-running memory retention remain unverified.

### Inspection and occurrence checks

On 2027-01-01 the inspection and occurrence changes were `IMPLEMENTED` and
`FOCUSED_TESTED` in debug mode. The pinned toolchain used `sccache` and
the candidate's `target/`. The private image and incremental state were
`target/fibers/inspection/universe.telosc` and `target/fibers/inspection/state/`.
The image SHA-256 was `77bfd575a0d70ef2e847a87cfd2c78185d0b503fdf407e3152a329e0af1db902`.

- The native surface check matched all 607 declarations. All 32 selected
  VM control and reactor tests passed, including inspection during delivery
  and collection after the last owner drops.
- All 25 selected concurrency fixtures passed. Ten cover wait inspection,
  including [cycles with exits](../../../../telos-core/tests/fixtures/language/concurrency/inspection_graph.telos),
  [adoption](../../../../telos-core/tests/fixtures/language/concurrency/inspection_adoption.telos)
  and [selection](../../../../telos-core/tests/fixtures/language/concurrency/communication_inspect_choice.telos).
  Six cover failure occurrences and nine exercise existing behavior.
- The [package test](../../../../telos-core/tests/core/modules/concurrency_artifact.rs)
  observed a parked job and preserved its failure across collection after
  removal of both packages' sources. The [CLI regression](../../../../telos-cli/tests/dev/traceback.rs)
  verified the producer and observer locations in a single JSON traceback.

See the [diagnostic walkthrough](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#occurrences-and-async-handoff)
for the capture and forwarding rules. This run did not repeat the timing
measurements or cover the full corpus.

### Callee evidence cache, ready-path skip, and expanded verification

Later on 2027-01-01 (debug mode, `sccache`, candidate `target/`, private
image SHA-256 `64857f51b8366bc59d7a1ee4dff85ccd0cdae9cbb228f43db6ddbc253d5326d6`),
two targeted optimizations eliminated the dominant measured dispatch cost:

- **Per-callable evidence layout cache** (`telos-core/src/typing/registry.rs`,
  `runtime_conformance.rs`): `READY`-triggered `sample` profiling of
  `driver.inspect` showed 834/1,655 VM dispatch samples (50.4%) inside
  `complete_runtime_conformance_environment`, dominated by uncached
  `callable_generic_evidence` scans over `snapshot.constructor_initializations`
  (355 samples). Caching `(MetadataPoolId, CallableRecordId) -> CachedCalleeEvidence`
  (invalidated on pool registration, receiver-authority publication, and
  declaration/module unregistration) removed that frame from the top profile
  and delivered **1.2×–2.8× speedups** across `new_caps_bench` and
  `fiber_costs_256` (`pending_future_settle_await` 628→227 µs,
  `executor_inspect_128` 1,034→557 ms, `settled_await` 52.8→29.4 µs,
  `buffered_channel` 541→318 µs, `skynet_1000` 218→127 µs).
- **Skip eager `WaitPlan` on already-settled `Future` combinators**
  (`packages/universe/src/concurrency/future.telos`): `map`, `inspectFailure`,
  and `catch` skip `WaitPlan` allocation when `isReady`; `then` and
  `recoverWith` keep their plans so `inspection_adoption.telos` still retires
  settled adoption routes. `ready_future_map_await` improved from 1,224 µs to
  945 µs (2.04× vs. original 1,931 µs) even under noisier background load.

Expanded debug verification on the updated code passed:

- Full `corpus::concurrency`: **145/145** positive + **19/19** negative
  (**164/164**, 0 failed) against strict private image `170d52e0…` (pre-test-only
  `traceback.rs` visibility edit).
- 33/33 `telos-core` lib tests (VM control, extended
  `control_phase_root_tracing_covers_all_variants`, disabled-capture human/JSON
  rendering, reactor, observation identity, `typing::registry`).
- New DIAG001 fixtures: `concurrency/occurrence_async_winners.telos`,
  `errors/occurrence_control_matrix.telos`, and
  `errors/occurrence_capture_contracts.telos` (all passed against strict
  private image `64857f51…`).
- Source-denied package artifact test
  (`modules_concurrency_artifact::generic_job_resumes_after_source_denied_package_loading`)
  and CLI JSON traceback regression
  (`traceback::awaited_failure_reports_the_producer_and_observer_on_their_own_fibers`)
  passed against `64857f51…`.
