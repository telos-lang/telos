# Generators and typed coroutines

[Design index](../README.md) · 33 · Proposed contract

## Narrow a protocol when the application permits it

A generator can yield strings and return a count. Its consumer must distinguish a yielded count from a final count even when both types happen to be `Int`. Keep the ordinary sum tag. The type of the next input is independent of the arguments used to construct the generator.

```telos
data CoroutineStop<Y, R> {
  Yielded(_ element: Y)
  Returned(_ result: R)
  Failed(_ cause: Raised)
}
```

A generator takes a closed entry and exposes `next()`. A uniform bidirectional coroutine takes a closed entry with a yield port, exposes `start()` once and `resume(input: S)` after each yield. Both can expose a typed terminal observation. The driver places control refusals outside the stop sum. A successful returned error object is still data. Bind initial arguments using a closure at construction. A zero-resume-input generator can use `Unit` privately.

## Worked exchange

A parser is constructed with a path. Calling `start` yields a first token. Calling `resume(true)` requests another token and may internally await a read. The original call remains open while waiting. The parser returns its second yield to the same consumer. Calling `resume(false)` returns a count and closes the terminal slot. A second `start`, input before the first yield or a call after completion returns a control refusal.

Implement the yield port using [per-request replies](../typing/14-typed-replies.md) or a private single response cell when every reply is S. A different reply type at each site needs the former. A uniform type cannot prove the order of arbitrary interactions. Preserve the broad legacy [consumer behavior](../execution/09-consumers.md) for existing callers.

## Abandonment and iteration

An owner closing a suspended generator takes responsibility for [discontinuation](../execution/11-unwind.md) and any further cleanup waits. Closing before first entry releases captures without invoking the body. Repeated close is idempotent after terminal cleanup. A generator that catches a close request and suspends again remains an outstanding obligation. Report the outstanding state and retain its stack.

Adapting a generator to an ordinary [iteration cursor](../../../../../docs/spec/universe/iteration.md) needs an explicit policy for terminal results, failures and early exit. Retain the terminal result on the owning generator. The cursor reports exhaustion after success and propagates uncaught failures at the next operation. Require explicit scoped closure for early exit. A promise that a cursor can be restarted or independently cloned needs a new entry factory.

Test an empty generator, equal yield and result types, typed boolean replies, a pending read between yields, an error payload, a refused duplicate turn and a suspended cleanup.
