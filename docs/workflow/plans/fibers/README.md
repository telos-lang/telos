# Fibers and programmable concurrency in Telos

Design proposal for one cooperative Telos VM. The baseline is `29140e0a5`. The [specification index](../../../../docs/spec/README.md) governs accepted behavior. This directory separates source evidence from proposed contracts and future validation. The numbers are navigation aids. They are independent of ticket and checkpoint identifiers.

For the current public APIs, executable examples and verification results, see [the implementation record](IMPLEMENTATION.md). The numbered documents below retain their original design baseline.

## Start here

Keep the stackful VM. Give its driver control at each suspension. Let Universe and application libraries decide which runnable goes next. Express data with existing generic classes and sums. Use ordinary arguments, traits and closures at the policy boundary. Restrict compiler work to preserving established semantics and correcting demonstrated gaps.

The first regression case was [an active timer mistaken for a dead end](foundation/02-timer-reproduction.md). A queue can be empty while a future is still capable of settling. The [progress contract](scheduling/18-progress.md) distinguishes those cases.

- For architecture review, read [the boundary](foundation/03-boundaries.md), [the four operations](execution/06-primitives.md), [the turn and wake protocol](execution/08-waits.md) and [decisions to review](delivery/47-decisions.md).
- For library design, follow [typed execution](typing/13-typed-execution.md) through [individual replies](typing/14-typed-replies.md), then [task ownership](universe/28-tasks.md) and [channel selection](communication/35-selection.md).
- For an alternative runtime, start with [the scheduler](scheduling/21-policy.md) and [two example drivers](scheduling/23-custom-drivers.md). Verify the package can do this with public operations only.
- For implementation sequencing, use [migration](delivery/45-migration.md) and [evidence requirements](delivery/46-validation.md). Every proposed API snippet illustrates a contract. No compilation or performance certification is implied.

## One wait from start to finish

```mermaid
sequenceDiagram
    participant C as Caller
    participant D as Executor
    participant S as Scheduler
    participant V as VM
    participant W as Wait owner
    participant E as Event source
    C->>D: Drive until the result settles
    D->>S: Select one eligible item
    S-->>D: Runnable
    D->>V: Redeem the current continuation
    V-->>D: Suspended with a fresh continuation
    D->>W: Bind continuation before publishing interest
    W->>E: Register typed delivery
    E-->>W: Completion
    W->>W: Commit answer and retire other claims
    W-->>D: Publish one committed wake
    D->>S: Admit one eligible turn
    D->>S: Select when eligible
    S-->>D: Runnable
    D->>V: Resume after the wait
    V-->>D: Returned
    D-->>C: Typed result
```

The diagram follows one successful pending wait. Other turns may run between registration and delivery. A manual consumer awaiting a yield stays attached across those turns. A ready observation can skip registration entirely.

## Evidence and constraints

| Document | Review question or obligation |
|---|---|
| [01 · What Telos runs today](foundation/01-current-model.md) | Map existing mechanisms to source and note where the old records disagree. |
| [02 · A pending timer mistaken for quiescence](foundation/02-timer-reproduction.md) | Preserve the 20 ms and 250 ms reproduction and the exact limits of its evidence. |
| [03 · Which layer decides what](foundation/03-boundaries.md) | Fix the design constraints, extension rights and implementation boundaries. |
| [04 · Execution, ownership and observation](foundation/04-roles.md) | Distinguish fibers, tasks, continuations and permissions through a worked example. |

## Execution and control

| Document | Review question or obligation |
|---|---|
| [05 · Keeping stackful execution](execution/05-stack-storage.md) | Specify the saved state, handoff cost and memory trade. |
| [06 · The execution primitive interface](execution/06-primitives.md) | Define create, resume, suspend and discontinue with their failure boundaries. |
| [07 · One-shot execution authority](execution/07-authority.md) | Validate identity, generation, queue reservations and attempts through aliases. |
| [08 · Registering and waking a suspended operation](execution/08-waits.md) | Prevent lost wakeups, duplicate delivery and reentrant publication. |
| [09 · Coroutine consumers and executor turns](execution/09-consumers.md) | Keep a manual call open across an unrelated asynchronous wait. |
| [10 · Suspension through callbacks](execution/10-native-calls.md) | Separate resumable native control from genuine host boundaries. |
| [11 · Discontinuation and cleanup](execution/11-unwind.md) | Define suspended unwinding, abandonment and cleanup that itself suspends. |
| [12 · Suspended roots and reclamation](execution/12-roots.md) | Trace every transfer and release stale captures safely. |

## Typing and proof preservation

| Document | Review question or obligation |
|---|---|
| [13 · Typed results over an opaque execution handle](typing/13-typed-execution.md) | Carry requests and returns through ordinary generic storage. |
| [14 · A different reply type at each suspension](typing/14-typed-replies.md) | Bind each request to its reply without inferring an entire protocol. |
| [15 · Flow typing across suspension](typing/15-refinements.md) | Keep stable facts, drop invalidated facts and test resumptions in guards. |
| [16 · Runtime typing and portable programs](typing/16-runtime-evidence.md) | Preserve generic evidence, frame identity and checked results across a switch. |

## Scheduling and events

| Document | Review question or obligation |
|---|---|
| [17 · Driving a computation](scheduling/17-executor.md) | Separate one turn, ready work, idle, target completion and service execution. |
| [18 · When the runtime can still progress](scheduling/18-progress.md) | Define blocking, quiescence and root await without confusing idle polls with failure. |
| [19 · External event delivery](scheduling/19-events.md) | Integrate the reactor with arbitrary executors through checked event registrations. |
| [20 · Timers and deadlines](scheduling/20-time.md) | Order equal deadlines, handle early returns and remove abandoned timers. |
| [21 · The scheduling contract](scheduling/21-policy.md) | Define runnable admission, FIFO order and third-party queue obligations. |
| [22 · Cooperative fairness](scheduling/22-fairness.md) | Relinquish execution explicitly and budget busy operations without implicit switches. |
| [23 · Writing a scheduler in Telos](scheduling/23-custom-drivers.md) | Follow a deterministic clock and frame-based driver through real decisions. |
| [24 · Executor ownership and shutdown](scheduling/24-shutdown.md) | Define driver entry, reentry, outstanding work and resource closure. |

## Universe APIs and ownership

| Document | Review question or obligation |
|---|---|
| [25 · Future observation and settlement](universe/25-futures.md) | Separate completion authority, outcome reads and detachable subscriptions. |
| [26 · Future composition and timeouts](universe/26-composition.md) | Specify chaining, recovery, adoption, races and losing interests. |
| [27 · Failure identity across a wait](universe/27-failures.md) | Distinguish returned errors, rejection, raised occurrences and fatal faults. |
| [28 · Task results and control](universe/28-tasks.md) | Give a computation a stable lifetime and separate join from cancellation authority. |
| [29 · Structured task scopes](universe/29-scopes.md) | Own children through admission, bounded execution and exit. |
| [30 · Cooperative cancellation](universe/30-cancellation.md) | Request, observe and resolve cancellation while preserving committed operations. |
| [31 · Supervision and detached work](universe/31-supervision.md) | Select failure policy and account for work beyond a local call. |
| [32 · Observing a live runtime](universe/32-observation.md) | Publish typed snapshots and bounded traces without granting control. |
| [33 · Generators and typed coroutines](universe/33-generators.md) | Separate initial arguments, yielded values, replies, return values and close. |

## Communication and coordination

| Document | Review question or obligation |
|---|---|
| [34 · Point-to-point channels](communication/34-channels.md) | Define buffering, admission, close and backpressure for typed endpoints. |
| [35 · Selecting among operations](communication/35-selection.md) | Choose one operation without consuming a losing message. |
| [36 · Mutual exclusion](communication/36-mutex.md) | Transfer ownership safely through cancellation and unwinding. |
| [37 · Counting permits](communication/37-semaphore.md) | Bound admission and account for reserved capacity. |
| [38 · Reusable barriers](communication/38-barrier.md) | Separate generations and resolve participant loss. |
| [39 · Broadcast and latest-value delivery](communication/39-distribution.md) | Specify fan-out, lag and per-subscriber retention separately. |
| [40 · A mailbox built from ordinary tasks](communication/40-mailboxes.md) | Compose a request protocol, bounded input and a supervisor without privileged scheduling. |

## Performance and measurement

| Document | Review question or obligation |
|---|---|
| [41 · Allocation and stack retention](performance/41-allocation.md) | Find unnecessary fibers, retained stacks and GC work before optimizing. |
| [42 · Optimizing the default executor](performance/42-fast-path.md) | Require equivalence with the Telos driver before enabling batching. |
| [43 · Measuring execution cost](performance/43-measurement.md) | Define timing boundaries, switch counts, allocation and memory experiments. |
| [44 · Latency under sustained load](performance/44-load.md) | Exercise wakeups, saturation, cancellation, timers and custom policies. |

## Adoption and review

| Document | Review question or obligation |
|---|---|
| [45 · Migration and compatibility](delivery/45-migration.md) | Sequence changes, preserve the current API and define reversibility. |
| [46 · Evidence required for adoption](delivery/46-validation.md) | Map claims to discriminating checks, integration evidence and stop conditions. |
| [47 · Decisions that need review](delivery/47-decisions.md) | Distinguish fixed constraints from proposed public behavior and blockers. |

## How to maintain these notes

Keep each rule in the document that owns its observable behavior. Link to that document when another subsystem depends on it. Preserve historical observations with the tested revision. Record future execution receipts in the owning workflow records. Before promoting any contract, reconcile the [existing plans index](../../../../docs/workflow/plans/README.md), [task ownership](../../../../docs/workflow/tasks/README.md), the relevant specification and current tests.
