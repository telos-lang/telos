# Execution, ownership and observation

[Design index](../README.md) · 04 · Proposed contract

## One operation, several owners

A page renderer starts a task that reads a document. The caller waits up to 100 ms. An indexer waits on the same read without that deadline. If the renderer times out at 100 ms and the read completes at 120 ms, the indexer still receives the document. The renderer has given up its subscription. It has no implicit right to stop the shared producer.

| Value | What it denotes | Who can change it |
|---|---|---|
| Fiber | One execution stack with a stable identity | The VM during checked transfers |
| Continuation | Right to enter one particular suspended position | Its holder can attempt one successful entry |
| Coroutine consumer | One caller waiting for a yield or terminal outcome | The current manual call establishes it |
| Runnable | One admission to a driver turn | The executor issues it, the scheduler orders it |
| Task | Managed computation and its terminal outcome | Its owner controls lifetime |
| Scope | Set of admitted and pending children with an exit obligation | The owning call closes it |
| Future | Observation of one eventual result | The producer owns settlement |
| Subscription | One observer's interest | That observer can detach it |
| Registration | A live interest in a source of progress | Its owner or terminal delivery retires it |
| Wake | Permission to make one specific wait eligible | The winning source consumes it |
| Reply | Right to supply one typed answer | Its recipient can try to answer once |

## Ownership changes during the read

1. A scope records the child before the scheduler can select its first turn.
2. The executor enters the fiber. A pending read transfers the next continuation to a wait record. The executor releases its active turn.
3. The renderer and indexer each add an interest to the future. Neither gets the producer's resumption handle.
4. The render deadline wins its local arbitration. Its timeout detaches that subscription. The read remains an eligible progress source.
5. Read completion commits the typed value, publishes readiness once and releases the registration. The indexer's next turn observes that value. A late timer cannot overwrite it.

Separate records cost memory. A runtime may fuse objects whose lifetimes coincide, provided that an additional observer or a detached subscription still has independent authority. Using a fiber handle for all roles would let an observer resume work still owned by a wait or force one result type into a heterogeneous queue.

A conformance test must exercise two observers with different deadlines, one early detachment and one successful result. Assert one producer start, one settlement and no retained subscription. [Wait arbitration](../execution/08-waits.md) owns the commit rule. [Task control](../universe/28-tasks.md) owns cancellation rights.
