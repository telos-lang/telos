# A different reply type at each suspension

[Design index](../README.md) · 14 · Proposed contract

## Protocol

A yielding computation may expect a string at one point and an integer at the next. A single response type on the fiber cannot describe that relationship without admitting impossible combinations. Bind the answer type on each operation.

```telos
data Question {
  Name(_ reply: Reply<String>)
  Age(_ reply: Reply<Int>)
}

let name: String = port.ask(|reply| Question::Name(reply))
let age: Int = port.ask(|reply| Question::Age(reply))
```

The ordinary method shape is `ask<A>(_ build: (Reply<A>) -> Q) -> A`. Its enclosing port carries `Q`. A concrete, controlled-construction `Reply<A>` exposes `tryReply(_ answer: A) -> Bool`. A handler matching `Question::Age(r)` can call `r.tryReply(37)`. Supplying a string must fail at the call. An arbitrary protocol may repeat either case. No sequence checking is implied.

## Installing the reply safely

Use the [typed wrapper](13-typed-execution.md) with an internal request that carries an installation closure. The public handler sees a `Question`. It never sees the continuation.

1. The running port allocates a private empty answer cell for this specific `A`. Its installation closure captures the cell and the builder. Suspend with the closure, keeping the builder uninvoked.
2. The driver obtains the fresh continuation, creates a [wait](../execution/08-waits.md), and gives the closure a wake right bound to that wait. Only now construct the reply and invoke the builder once. The builder runs on the driver's registration path. It must only construct the request. An attempted suspension there is a checked misuse.
3. Publish the request to the handler after installation. A builder or handler may answer immediately. Commit before enqueue, defer actual driving and avoid duplicate publication if the builder already answered. A raised failure before a win fails this operation. After a win the failure has its own observer.
4. A successful reply stores a typed answer before scheduling. A stale reply returns false without changing the answer. Resume reads and clears the answer once. On cancellation, revoke the wait and release captures. A retained old reply must never keep the full stack alive after revocation.

## Negative cases

Test the same answer type twice at different sites and replay the first reply at the second. The original generation must fail. Use a handler that tries to answer from within registration, a handler that never answers and one that raises. A missing reply with no live producer leads to [quiescence](../scheduling/18-progress.md). A completion carrying `None` is a legitimate answer.

This design trades a private cell and closure for per-site static checking. A compiler probe may establish a cheaper direct lowering later. Type checking and overload selection must remain ordinary Telos calls.
