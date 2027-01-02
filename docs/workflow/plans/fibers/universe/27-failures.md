# Failure identity across a wait

[Design index](../README.md) · 27 · Proposed contract

## Semantic distinction

[Accepted guest raises](../../../../spec/lang/diagnostic/error-model.md) include structured thrown values outside the current class hierarchy. Fatal faults bypass guest recovery. The [diagnostic decisions](../../universe/errors/decisions.md) introduce a distinct occurrence named `Raised` and a heterogeneous error view. The terms here describe their roles. Do not require that a transitional build already exposes them.

| Producer | What crosses the boundary | What the next observer sees |
|---|---|---|
| Body returns an error object or `Result::Error(e)` | Successful value | Ordinary return, no fabricated raise |
| Source explicitly rejects with e | Error value with no captured occurrence | Outcome read is inert. Await raises at the observation site. |
| Body raises e and no handler catches it | Saved occurrence before destructive unwind | Await preserves the first origin and appends an observer-local boundary |
| Recovery callback raises f | New occurrence referring to the callback | The derived result fails without overwriting the source |
| Task acknowledges cancellation | Dedicated terminal cancellation reason | Join observes cancellation. Await follows the task contract. |
| Host resource termination or fatal VM fault | Host outcome | No ordinary failed future or guest cancellation |

## Propagation

A terminal observer captures failure once, even if the consumer chain is empty. Keep the original guest value, occurrence where present, first site and displacement semantics. Preserve the value's concrete identity and applicable evidence. Map, race and failed adoption that merely forward a failure carry the same private representation. `outcome` and `allSettled` may project to value-level results without destroying it. A raw manual `call` delivers a raise at its caller. A protected `try` follows the compatibility capture rule.

Two waiters at different sites must see a common origin with private observation boundaries. Never append to one shared mutable traceback. Render lazily and limit retained trace metadata. Do not retain the completed execution merely to reconstruct a later stack. Capture before losing the frames. [Supervision](31-supervision.md) accounts for failures without a receiving task.

## Integration boundary

[T0251](../../../tasks/closed/universe.errors.async.md) owns asynchronous capture, rejection and observation. [T0274](../../../tasks/universe/errors/universe.errors.fiber-errors.md) owns lifecycle, timeout and quiescence conditions. Carry their actual public types through the final API. Until available, a private adapter may preserve the current payload exactly. Block public promotion if an adapter would erase origin, cast a structured value to a class or swallow a fatal exit.

An error string is cheaper to pass but cannot preserve matching identity. Compare original and projected outcomes before and after two awaits. Raise a different error in a recovery callback. Check distinct sites, one terminal observer per action and unmodified source evidence. Include a successfully yielded error as the negative control.
